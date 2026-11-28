#!/usr/bin/env python3
"""Usage:
  uv run --with pillow tools/social.py deck
  uv run --with pillow tools/social.py render [<slug> | --all | --pair <s1> <s2>]
  uv run --with pillow tools/social.py draft <slug> [--force]
  uv run --with pillow tools/social.py stage <slug> [--image showcase|portrait] [--post N] [--open-chrome]
  uv run --with pillow tools/social.py mark <slug> [<tweet-url>]

Prepare non-spammy X/social Model Card drops for Berreta Futura, enforce the
house social rules in docs/SOCIAL_WRITING.md (zero U+2014 em dashes, <=5 posts,
source links, 280-char X budget), copy card PNGs to the macOS clipboard, and
open the X composer in desktop Google Chrome (never an embedded webview).
"""

import datetime as dt
import html
import json
import math
import pathlib
import re
import subprocess
import sys
import urllib.parse

from PIL import Image, ImageChops, ImageDraw, ImageFilter

URL_RE = re.compile(r"https?://\S+")
OG_IMAGE_RE = re.compile(r'<meta property="og:image" content="https://[^/]+/(img/[^"]+)"')
BACK_IMG_RE = re.compile(r'mtg-back"><img[^>]+srcset="[^"]*?(img/[a-f0-9]+-\d+\.jpg)\s+\d+w"')
SOURCE_RE = re.compile(r'<p class="source"><a href="([^"]+)"')


def repo_root() -> pathlib.Path:
    return pathlib.Path(__file__).resolve().parent.parent


def social_dir() -> pathlib.Path:
    path = repo_root() / ".magazine/social"
    path.mkdir(parents=True, exist_ok=True)
    return path


def slugify(text: str) -> str:
    cleaned = re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")
    return cleaned


def find_card_jsons() -> dict[str, dict]:
    root = repo_root()
    paths = sorted(root.glob("cards/*/card.json")) + sorted(
        root.glob("editions/*/run-*/articles/*/card*.json")
    )
    by_slug: dict[str, dict] = {}
    for path in paths:
        try:
            data = json.loads(path.read_text())
        except (OSError, json.JSONDecodeError):
            continue
        name = data.get("name")
        if name:
            by_slug[slugify(name)] = data
    return by_slug


def load_ledger() -> dict[str, dict]:
    path = social_dir() / "ledger.json"
    if not path.is_file():
        return {}
    return json.loads(path.read_text())


def load_deck() -> list[dict]:
    root = repo_root()
    jsons = find_card_jsons()
    ledger = load_ledger()
    cards_dir = root / "site/cards"
    out = []
    for page in sorted(cards_dir.glob("*/index.html")):
        slug = page.parent.name
        raw = page.read_text()
        og_m = OG_IMAGE_RE.search(raw)
        bk_m = BACK_IMG_RE.search(raw)
        src_m = SOURCE_RE.search(raw)
        if not og_m or slug not in jsons:
            continue
        meta = jsons[slug]
        out.append(
            {
                "slug": slug,
                "card": meta,
                "card_url": f"https://berreta.franleplant.com/cards/{slug}/",
                "source_url": html.unescape(src_m.group(1)) if src_m else "",
                "front_path": root / "site" / og_m.group(1),
                "back_path": (root / "site" / bk_m.group(1)) if bk_m else None,
                "posted": ledger.get(slug),
            }
        )
    out.sort(key=lambda c: (c["card"].get("released") or "", c["slug"]), reverse=True)
    return out


def get_entry(slug: str) -> dict:
    for item in load_deck():
        if item["slug"] == slug:
            return item
    valid = ", ".join(c["slug"] for c in load_deck())
    sys.exit(f"unknown card slug '{slug}'. Available: {valid}")


def rounded_card(path: pathlib.Path, target_h: int) -> Image.Image:
    src = Image.open(path).convert("RGBA")
    scale = target_h / src.height
    target_w = round(src.width * scale)
    resized = src.resize((target_w, target_h), Image.Resampling.LANCZOS)
    mask = Image.new("L", (target_w, target_h), 0)
    radius = max(18, round(target_w * 0.044))
    ImageDraw.Draw(mask).rounded_rectangle(
        (2, 2, target_w - 3, target_h - 3), radius=radius, fill=255
    )
    resized.putalpha(ImageChops.multiply(resized.getchannel("A"), mask))
    return resized


def studio_canvas(width: int, height: int) -> Image.Image:
    base = Image.new("RGBA", (width, height), (15, 16, 21, 255))
    glow = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    draw = ImageDraw.Draw(glow)
    cx, cy = width // 2, height // 2
    for step in range(8, 0, -1):
        rx = int(width * 0.46 * step / 8)
        ry = int(height * 0.46 * step / 8)
        draw.ellipse((cx - rx, cy - ry, cx + rx, cy + ry), fill=(52, 42, 74, 14))
    return Image.alpha_composite(base, glow.filter(ImageFilter.GaussianBlur(48)))


def paste_tilted(
    canvas: Image.Image, card: Image.Image, angle: float, center: tuple[int, int]
) -> None:
    rotated = card.rotate(angle, resample=Image.Resampling.BICUBIC, expand=True)
    alpha = rotated.getchannel("A")
    shadow_alpha = alpha.point(lambda p: int(p * 0.62)).filter(ImageFilter.GaussianBlur(24))
    shadow = Image.new("RGBA", rotated.size, (4, 5, 8, 0))
    shadow.putalpha(shadow_alpha)
    sx = center[0] - rotated.width // 2 + 12
    sy = center[1] - rotated.height // 2 + 22
    canvas.alpha_composite(shadow, (sx, sy))
    cx = center[0] - rotated.width // 2
    cy = center[1] - rotated.height // 2
    canvas.alpha_composite(rotated, (cx, cy))


def render_one(entry: dict) -> tuple[pathlib.Path, pathlib.Path]:
    out_dir = social_dir() / entry["slug"]
    out_dir.mkdir(parents=True, exist_ok=True)
    portrait_img = rounded_card(entry["front_path"], 1440)
    portrait_bg = Image.new("RGBA", portrait_img.size, (15, 16, 21, 255))
    portrait_bg.alpha_composite(portrait_img, (0, 0))
    portrait_path = out_dir / "portrait.png"
    portrait_bg.convert("RGB").save(portrait_path, optimize=True)

    canvas = studio_canvas(1600, 1200)
    front = rounded_card(entry["front_path"], 980)
    if entry["back_path"] and entry["back_path"].is_file():
        back = rounded_card(entry["back_path"], 940)
        paste_tilted(canvas, back, 9.5, (650, 610))
        paste_tilted(canvas, front, -2.0, (935, 595))
    else:
        paste_tilted(canvas, front, 0.0, (800, 600))
    showcase_path = out_dir / "showcase.png"
    canvas.convert("RGB").save(showcase_path, optimize=True)
    return portrait_path, showcase_path


def render_pair(first: dict, second: dict) -> pathlib.Path:
    slug = f"{first['slug']}--{second['slug']}"
    out_dir = social_dir() / slug
    out_dir.mkdir(parents=True, exist_ok=True)
    canvas = studio_canvas(1760, 1180)
    if first["back_path"] and first["back_path"].is_file():
        back = rounded_card(first["back_path"], 880)
        paste_tilted(canvas, back, 0.0, (880, 540))
    left = rounded_card(first["front_path"], 880)
    right = rounded_card(second["front_path"], 880)
    paste_tilted(canvas, left, 4.0, (475, 605))
    paste_tilted(canvas, right, -4.0, (1285, 605))
    out_path = out_dir / "showcase.png"
    canvas.convert("RGB").save(out_path, optimize=True)
    return out_path


def format_cost(card: dict) -> str:
    costs = card.get("cost") or []
    parts = [f"{c['label']} {c['value']}" for c in costs]
    return " / ".join(parts) if parts else "pricing unlisted"


def default_posts(entry: dict) -> list[str]:
    c = entry["card"]
    bench = c.get("benchmark") or {}
    bench_line = ""
    if bench.get("name") and bench.get("score"):
        bench_line = f"{bench['name']}: {bench['score']}{bench.get('unit', '')}."
    strength = (c.get("strength") or "").rstrip(".")
    weakness = (c.get("weakness") or "").rstrip(".")
    line1 = f"Model Card: {c['name']} ({c['lab']}) - {format_cost(c)} per 1M tokens."
    details = [p for p in [bench_line, f"Best at: {strength}." if strength else ""] if p]
    line2 = " ".join(details)
    line3 = f"Watch out: {weakness}." if weakness else (c.get("traits") or [""])[0]
    tweet1 = "\n\n".join(part for part in [line1, line2, line3] if part)
    if x_length(tweet1) > 280:
        tweet1 = "\n\n".join(part for part in [line1, line3] if part)
    src = entry["source_url"]
    reply_lines = [f"Interactive card + full notes: {entry['card_url']}"]
    if src:
        reply_lines.append(f"Source ({c['lab']}): {src}")
    return [tweet1, "\n".join(reply_lines)]


def x_length(text: str) -> int:
    stripped = URL_RE.sub("X" * 23, text)
    return len(stripped)


def validate_posts(posts: list[str], source_url: str) -> list[str]:
    errors = []
    if not posts or len(posts) > 5:
        errors.append(f"thread has {len(posts)} posts; docs/SOCIAL_WRITING.md caps threads at 5")
    for idx, post in enumerate(posts, 1):
        if "\u2014" in post:
            errors.append(f"post {idx} contains banned em dash U+2014")
        count = x_length(post)
        if count > 280:
            errors.append(f"post {idx} is {count}/280 X characters")
    if source_url and not any(source_url in p for p in posts):
        errors.append(f"thread is missing source link ({source_url})")
    return errors


def draft_path(slug: str) -> pathlib.Path:
    out_dir = social_dir() / slug
    out_dir.mkdir(parents=True, exist_ok=True)
    return out_dir / "post.json"


def ensure_draft(entry: dict, force: bool = False) -> dict:
    path = draft_path(entry["slug"])
    if path.is_file() and not force:
        return json.loads(path.read_text())
    _, showcase = render_one(entry)
    payload = {
        "slug": entry["slug"],
        "image": showcase.name,
        "source_url": entry["source_url"],
        "card_url": entry["card_url"],
        "posts": default_posts(entry),
    }
    path.write_text(json.dumps(payload, indent=2) + "\n")
    return payload


def copy_png_to_clipboard(image_path: pathlib.Path) -> None:
    escaped = str(image_path.resolve()).replace('"', '\\"')
    script = f'set the clipboard to (read (POSIX file "{escaped}") as «class PNGf»)'
    subprocess.run(["/usr/bin/osascript", "-e", script], check=True)


def open_in_desktop_chrome(text: str) -> None:
    encoded = urllib.parse.quote(text, safe="")
    url = f"https://x.com/compose/post?text={encoded}"
    subprocess.run(["/usr/bin/open", "-a", "Google Chrome", url], check=True)


def cmd_deck() -> int:
    deck = load_deck()
    print(f"=== Berreta Futura Model Card Deck ({len(deck)} published cards) ===")
    for idx, item in enumerate(deck, 1):
        c = item["card"]
        status = f"posted {item['posted']['date']}" if item["posted"] else "READY"
        print(
            f"{idx:2d}. {item['slug']:20s} | {c['name']:18s} | {c['lab']:22s} "
            f"| {c.get('released', ''):10s} | {status}"
        )
    return 0


def cmd_render(args: list[str]) -> int:
    if not args or args == ["--all"]:
        for item in load_deck():
            p_path, s_path = render_one(item)
            print(f"rendered {item['slug']}: {s_path} + {p_path.name}")
        return 0
    if len(args) == 3 and args[0] == "--pair":
        out = render_pair(get_entry(args[1]), get_entry(args[2]))
        print(f"rendered pair: {out}")
        return 0
    if len(args) == 1:
        p_path, s_path = render_one(get_entry(args[0]))
        print(f"rendered {args[0]}:\n  showcase: {s_path}\n  portrait: {p_path}")
        return 0
    sys.exit(__doc__)


def cmd_draft(args: list[str]) -> int:
    if not args or len(args) > 2:
        sys.exit(__doc__)
    force = len(args) == 2 and args[1] == "--force"
    entry = get_entry(args[0])
    payload = ensure_draft(entry, force=force)
    path = draft_path(entry["slug"])
    print(f"draft file: {path}")
    for idx, post in enumerate(payload["posts"], 1):
        print(f"\n--- Post {idx} ({x_length(post)}/280 chars) ---\n{post}")
    errs = validate_posts(payload["posts"], payload["source_url"])
    if errs:
        sys.exit("validation errors:\n- " + "\n- ".join(errs))
    return 0


def parse_stage_opts(args: list[str]) -> tuple[str, str, int, bool]:
    if not args:
        sys.exit(__doc__)
    slug = args[0]
    img_kind = "showcase"
    post_idx = 1
    open_chrome = False
    i = 1
    while i < len(args):
        if args[i] == "--image" and i + 1 < len(args):
            img_kind = args[i + 1]
            i += 2
        elif args[i] == "--post" and i + 1 < len(args):
            post_idx = int(args[i + 1])
            i += 2
        elif args[i] == "--open-chrome":
            open_chrome = True
            i += 1
        else:
            sys.exit(__doc__)
    return slug, img_kind, post_idx, open_chrome


def cmd_stage(args: list[str]) -> int:
    slug, img_kind, post_idx, open_chrome = parse_stage_opts(args)
    entry = get_entry(slug)
    payload = ensure_draft(entry)
    posts = payload["posts"]
    errs = validate_posts(posts, payload["source_url"])
    if errs:
        sys.exit("refusing to stage invalid copy:\n- " + "\n- ".join(errs))
    if post_idx < 1 or post_idx > len(posts):
        sys.exit(f"--post must be between 1 and {len(posts)}")
    if URL_RE.search(posts[0]):
        print("note: Post 1 has a URL; X reaches further when links stay in Post 2.")
    img_file = "portrait.png" if img_kind == "portrait" else "showcase.png"
    img_path = social_dir() / slug / img_file
    if not img_path.is_file():
        render_one(entry)
    for idx, text in enumerate(posts, 1):
        marker = ">>" if idx == post_idx else "  "
        print(f"{marker} Post {idx}/{len(posts)} ({x_length(text)}/280 chars):\n{text}\n")
    print(f"Image ({img_kind}): {img_path}")
    if not open_chrome:
        print("Approval gate: review exact copy above, then re-run with --open-chrome.")
        return 0
    if post_idx == 1:
        copy_png_to_clipboard(img_path)
        print("Copied PNG to macOS clipboard (press Cmd+V inside the X composer in Chrome).")
    open_in_desktop_chrome(posts[post_idx - 1])
    print(f"Opened Post {post_idx} in desktop Google Chrome. Final click on Post stays yours.")
    return 0


def cmd_mark(args: list[str]) -> int:
    if not args or len(args) > 2:
        sys.exit(__doc__)
    entry = get_entry(args[0])
    ledger = load_ledger()
    ledger[entry["slug"]] = {
        "date": dt.date.today().isoformat(),
        "url": args[1] if len(args) == 2 else "",
    }
    (social_dir() / "ledger.json").write_text(json.dumps(ledger, indent=2) + "\n")
    print(f"marked {entry['slug']} as posted ({ledger[entry['slug']]['date']})")
    return 0


def main() -> int:
    argv = sys.argv[1:]
    if not argv or argv[0] in ("-h", "--help"):
        sys.exit(__doc__)
    sub, rest = argv[0], argv[1:]
    dispatch = {
        "deck": lambda: cmd_deck(),
        "render": lambda: cmd_render(rest),
        "draft": lambda: cmd_draft(rest),
        "stage": lambda: cmd_stage(rest),
        "mark": lambda: cmd_mark(rest),
    }
    if sub not in dispatch:
        sys.exit(__doc__)
    return math.floor(dispatch[sub]())


if __name__ == "__main__":
    raise SystemExit(main())
