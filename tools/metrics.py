#!/usr/bin/env python3
"""Usage: uv run tools/metrics.py [--days N] [--record] [--json]

Report complete UTC days of traffic and cumulative downloads for Berreta Futura from Cloudflare Web
Analytics (RUM), Cloudflare Zone Analytics, and GitHub Releases. Uses local
wrangler OAuth and gh CLI sessions; prints no credentials and stores optional
snapshots in .magazine/metrics-history.jsonl (gitignored).
"""

import argparse
import datetime as dt
import json
import pathlib
import subprocess
import sys
import tomllib
import urllib.request

GQL_QUERY = """
query($accountTag: string, $zoneTag: string, $sinceD: Date, $untilD: Date, $sinceT: Time, $untilT: Time, $host: string) {
  viewer {
    accounts(filter: {accountTag: $accountTag}) {
      byDay: rumPageloadEventsAdaptiveGroups(
        limit: 90, orderBy: [date_ASC],
        filter: {datetime_geq: $sinceT, datetime_lt: $untilT, requestHost: $host}
      ) { count sum { visits } dimensions { date } }
      topPages: rumPageloadEventsAdaptiveGroups(
        limit: 40, orderBy: [count_DESC],
        filter: {datetime_geq: $sinceT, datetime_lt: $untilT, requestHost: $host}
      ) { count sum { visits } dimensions { requestPath } }
      referrers: rumPageloadEventsAdaptiveGroups(
        limit: 1000, orderBy: [sum_visits_DESC],
        filter: {datetime_geq: $sinceT, datetime_lt: $untilT, requestHost: $host}
      ) { count sum { visits } dimensions { refererHost } }
      countries: rumPageloadEventsAdaptiveGroups(
        limit: 15, orderBy: [count_DESC],
        filter: {datetime_geq: $sinceT, datetime_lt: $untilT, requestHost: $host}
      ) { count sum { visits } dimensions { countryName } }
    }
    zones(filter: {zoneTag: $zoneTag}) {
      edgeDays: httpRequests1dGroups(
        limit: 90, orderBy: [date_ASC],
        filter: {date_geq: $sinceD, date_leq: $untilD}
      ) { dimensions { date } sum { requests pageViews } uniq { uniques } }
    }
  }
}
"""


def repo_root() -> pathlib.Path:
    return pathlib.Path(__file__).resolve().parent.parent


def load_site_config() -> dict:
    cfg = tomllib.loads((repo_root() / "magazine.toml").read_text())
    return cfg["site"]


def wrangler_token() -> str:
    result = subprocess.run(
        ["npx", "wrangler@4", "auth", "token", "--json"],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode == 0:
        auth = json.loads(result.stdout)
        if token := auth.get("token") or auth.get("oauth_token"):
            return token
    sys.exit("Wrangler authentication unavailable. Run `npx wrangler login`.")


def referral_channel(host: str) -> str:
    domains = {
        "ai": (
            "chatgpt.com",
            "chat.openai.com",
            "perplexity.ai",
            "claude.ai",
            "gemini.google.com",
            "copilot.microsoft.com",
            "grok.com",
        ),
        "search": (
            "google.com",
            "google.com.ar",
            "google.co.uk",
            "bing.com",
            "duckduckgo.com",
            "search.yahoo.com",
            "ecosia.org",
            "search.brave.com",
            "kagi.com",
        ),
    }
    host = host.lower().rstrip(".").removeprefix("www.")
    for channel, roots in domains.items():
        if host in roots:
            return channel
    return "other"


def cf_request(token: str, path: str, payload: dict | None = None) -> dict:
    body = None if payload is None else json.dumps(payload).encode()
    req = urllib.request.Request(
        f"https://api.cloudflare.com/client/v4{path}",
        data=body,
        headers={"Authorization": f"Bearer {token}", "Content-Type": "application/json"},
    )
    with urllib.request.urlopen(req, timeout=20) as resp:
        return json.loads(resp.read().decode())


def resolve_cf_ids(token: str, host: str) -> tuple[str, str]:
    zones = cf_request(token, "/zones?per_page=50").get("result") or []
    for zone in zones:
        name = zone["name"]
        if host == name or host.endswith(f".{name}"):
            return zone["account"]["id"], zone["id"]
    sys.exit(f"no Cloudflare zone found matching {host}")


def fetch_cloudflare(days: int, host: str) -> dict:
    token = wrangler_token()
    account_id, zone_id = resolve_cf_ids(token, host)
    end = dt.datetime.now(dt.timezone.utc).date()
    since = end - dt.timedelta(days=days)
    last = end - dt.timedelta(days=1)
    variables = {
        "accountTag": account_id,
        "zoneTag": zone_id,
        "sinceD": since.isoformat(),
        "untilD": last.isoformat(),
        "sinceT": since.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "untilT": end.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "host": host,
    }
    res = cf_request(token, "/graphql", {"query": GQL_QUERY, "variables": variables})
    if res.get("errors"):
        sys.exit(f"Cloudflare GraphQL error: {res['errors'][0].get('message')}")
    viewer = res["data"]["viewer"]
    acct = viewer["accounts"][0]
    edge = viewer["zones"][0]["edgeDays"]
    pageviews = sum(row["count"] for row in acct["byDay"])
    visits = sum(row["sum"]["visits"] for row in acct["byDay"])
    return {
        "host": host,
        "days": days,
        "first_day": since.isoformat(),
        "last_day": last.isoformat(),
        "referral_visits": {
            channel: sum(
                row["sum"]["visits"]
                for row in acct["referrers"]
                if referral_channel(row["dimensions"]["refererHost"] or "") == channel
            )
            for channel in ("search", "ai")
        },
        "rum_visits": visits,
        "rum_pageviews": pageviews,
        "by_day": [
            {"date": r["dimensions"]["date"], "visits": r["sum"]["visits"], "pageviews": r["count"]}
            for r in acct["byDay"]
        ],
        "referrers": [
            {
                "host": r["dimensions"]["refererHost"] or "(direct)",
                "visits": r["sum"]["visits"],
                "pageviews": r["count"],
            }
            for r in acct["referrers"]
        ],
        "top_pages": [
            {
                "path": r["dimensions"]["requestPath"],
                "visits": r["sum"]["visits"],
                "pageviews": r["count"],
            }
            for r in acct["topPages"]
        ],
        "countries": [
            {
                "country": r["dimensions"]["countryName"],
                "visits": r["sum"]["visits"],
                "pageviews": r["count"],
            }
            for r in acct["countries"]
        ],
        "zone_edge": {
            "requests": sum(r["sum"]["requests"] for r in edge),
            "pageviews": sum(r["sum"]["pageViews"] for r in edge),
            "daily_uniques_sum": sum(r["uniq"]["uniques"] for r in edge),
        },
    }


def gh_json(endpoint: str) -> object:
    gh = "gh"
    if pathlib.Path("/opt/homebrew/bin/gh").is_file():
        gh = "/opt/homebrew/bin/gh"
    cmd = [gh, "api", endpoint]
    if endpoint.endswith("/releases"):
        cmd.append("--paginate")
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if proc.returncode != 0:
        return None
    return json.loads(proc.stdout)


def fetch_github(repo: str) -> dict:
    meta = gh_json(f"repos/{repo}") or {}
    views = gh_json(f"repos/{repo}/traffic/views") or {}
    releases = gh_json(f"repos/{repo}/releases") or []
    by_issue = []
    by_format: dict[str, int] = {}
    total_downloads = 0
    for rel in sorted(releases, key=lambda r: r.get("tag_name", ""), reverse=True):
        assets = rel.get("assets") or []
        issue_sum = 0
        formats = {}
        for asset in assets:
            cnt = int(asset.get("download_count", 0))
            issue_sum += cnt
            total_downloads += cnt
            suffix = asset.get("name", "").rsplit("-", 1)[-1]
            formats[suffix] = formats.get(suffix, 0) + cnt
            by_format[suffix] = by_format.get(suffix, 0) + cnt
        by_issue.append(
            {
                "tag": rel.get("tag_name", ""),
                "published": (rel.get("published_at") or "")[:10],
                "downloads": issue_sum,
                "formats": formats,
            }
        )
    return {
        "repo": repo,
        "stars": meta.get("stargazers_count", 0),
        "forks": meta.get("forks_count", 0),
        "homepage": meta.get("homepage") or "(unset)",
        "description": meta.get("description") or "(unset)",
        "views_14d": views.get("count", 0),
        "uniques_14d": views.get("uniques", 0),
        "total_downloads": total_downloads,
        "downloads_by_format": by_format,
        "recent_issues": by_issue[:8],
    }


def record_snapshot(report: dict) -> dict | None:
    log_path = repo_root() / ".magazine/metrics-history.jsonl"
    log_path.parent.mkdir(parents=True, exist_ok=True)
    prev = None
    if log_path.is_file():
        lines = [ln for ln in log_path.read_text().splitlines() if ln.strip()]
        if lines:
            prev = json.loads(lines[-1])
    with log_path.open("a", encoding="utf-8") as fh:
        fh.write(json.dumps(report) + "\n")
    return prev


def print_referrers(cf: dict) -> None:
    host = cf["host"]
    external = [r for r in cf["referrers"] if r["host"] not in ("(direct)", host)]
    print(f"\nReferrers ({cf['days']}d):")
    if not cf["referrers"]:
        print("  (no RUM events recorded)")
        return
    for row in cf["referrers"][:10]:
        tag = "internal" if row["host"] == host else "source"
        print(f"  {row['host']:30s} {row['visits']:5d} visits  {row['pageviews']:5d} pv  [{tag}]")
    if not external:
        print("  ! 0 external referrer visits detected yet (all visits direct/internal).")


def print_pages(cf: dict) -> None:
    cards = [p for p in cf["top_pages"] if p["path"].startswith("/cards")]
    print(f"\nTop Pages ({cf['days']}d):")
    for row in cf["top_pages"][:12]:
        print(f"  {row['path']:48s} {row['visits']:5d} visits  {row['pageviews']:5d} pv")
    card_pv = sum(p["pageviews"] for p in cards)
    print(f"  Model Cards (/cards/*) subtotal: {card_pv} pageviews across {len(cards)} paths")


def print_report(report: dict, prev: dict | None) -> None:
    cf = report["cloudflare"]
    gh = report["github"]
    print(f"=== Berreta Futura Growth Scoreboard ({report['timestamp'][:10]}) ===")
    print(
        f"Web ({cf['host']}, last {cf['days']}d): "
        f"{cf['rum_visits']} visits | {cf['rum_pageviews']} pageviews"
    )
    referrals = cf["referral_visits"]
    print(
        f"Known referring hosts ({cf['first_day']} to {cf['last_day']} UTC): "
        f"{referrals['search']} search visits | {referrals['ai']} AI visits"
    )
    edge = cf["zone_edge"]
    print(
        f"Zone Edge ({cf['days']}d, whole domain): "
        f"{edge['requests']} requests | {edge['pageviews']} edge pv | {edge['daily_uniques_sum']} daily-uniques"
    )
    print(
        f"GitHub ({gh['repo']}): {gh['stars']} stars | "
        f"{gh['views_14d']} repo views (14d) | {gh['total_downloads']} release downloads"
    )
    if gh["homepage"] == "(unset)" or gh["description"] == "(unset)":
        print(f"  ! Repo metadata gap: homepage={gh['homepage']}, description={gh['description']}")
    if prev and prev["cloudflare"]["days"] == cf["days"] and "last_day" in prev["cloudflare"]:
        d_vis = cf["rum_visits"] - prev["cloudflare"]["rum_visits"]
        d_dl = gh["total_downloads"] - prev["github"]["total_downloads"]
        print(f"Delta vs {prev['timestamp'][:10]}: {d_vis:+d} visits, {d_dl:+d} release downloads")
    print_referrers(cf)
    print_pages(cf)
    print("\nRecent Issue Downloads (GitHub Releases):")
    for issue in gh["recent_issues"]:
        fmts = ", ".join(f"{k}:{v}" for k, v in sorted(issue["formats"].items()))
        print(
            f"  {issue['tag']:11s} ({issue['published']})  total={issue['downloads']:3d}  [{fmts}]"
        )


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--days", type=int, default=30)
    parser.add_argument("--record", action="store_true")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("-h", "--help", action="store_true")
    args = parser.parse_args(argv)
    if args.help or args.days < 1:
        sys.exit(__doc__)
    return args


def main() -> int:
    args = parse_args(sys.argv[1:])
    site = load_site_config()
    host = site["base_url"].replace("https://", "").replace("http://", "").strip("/")
    report = {
        "timestamp": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "cloudflare": fetch_cloudflare(args.days, host),
        "github": fetch_github(site["repo"]),
    }
    prev = record_snapshot(report) if args.record else None
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print_report(report, prev)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
