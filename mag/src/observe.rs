use anyhow::Result;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(clap::Args)]
pub struct StatsArgs {
    #[arg(help = "Filter to one edition id (e.g. 023)")]
    pub edition: Option<String>,
    #[arg(long, help = "Show slowest calls and commands")]
    pub slow: bool,
    #[arg(long, help = "Show gate rejections, retries, and failures")]
    pub gates: bool,
    #[arg(long, help = "Emit structured JSON instead of tables")]
    pub json: bool,
}

struct Context {
    cmd: String,
    edition: Option<String>,
}

static CTX: OnceLock<Context> = OnceLock::new();
static FILE_LOCK: Mutex<()> = Mutex::new(());
const EVENTS_PATH: &str = ".magazine/events.jsonl";

pub fn init(cmd: &str, edition: Option<String>) {
    let _ = CTX.set(Context {
        cmd: cmd.to_string(),
        edition,
    });
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

pub fn first_line(s: &str) -> String {
    s.lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .chars()
        .take(200)
        .collect()
}

fn append_event(val: &serde_json::Value) {
    let _guard = FILE_LOCK.lock().unwrap();
    let path = Path::new(EVENTS_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{val}");
    }
}

pub fn record_cmd(seconds: f64, exit: i32, error: Option<&str>) {
    let Some(ctx) = CTX.get() else {
        return;
    };
    append_event(&serde_json::json!({
        "kind": "cmd",
        "ts": crate::caller::now_stamp(),
        "cmd": ctx.cmd,
        "edition": ctx.edition,
        "seconds": round1(seconds),
        "ok": exit == 0 && error.is_none(),
        "exit": exit,
        "error": error.map(first_line),
    }));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CallOutcome {
    Ok,
    Rejected,
    Timeout,
    Transport,
    #[serde(other)]
    Other,
}

pub(crate) fn record_call(
    label: &str,
    model: &str,
    attempt: u32,
    seconds: f64,
    usd: Option<f64>,
    outcome: CallOutcome,
    error: Option<&str>,
) {
    let Some(ctx) = CTX.get() else {
        return;
    };
    append_event(&serde_json::json!({
        "kind": "call",
        "ts": crate::caller::now_stamp(),
        "cmd": ctx.cmd,
        "edition": ctx.edition,
        "label": label,
        "model": model,
        "attempt": attempt,
        "seconds": round4(seconds),
        "usd": usd.map(round4),
        "outcome": outcome,
        "error": error.map(first_line),
    }));
}

pub fn record_image(label: &str, seconds: f64, status: &str, error: Option<&str>) {
    let Some(ctx) = CTX.get() else {
        return;
    };
    append_event(&serde_json::json!({
        "kind": "image",
        "ts": crate::caller::now_stamp(),
        "cmd": ctx.cmd,
        "edition": ctx.edition,
        "label": label,
        "seconds": round1(seconds),
        "status": status,
        "error": error.map(first_line),
    }));
}

#[derive(Clone, Serialize)]
struct CallRow {
    edition: String,
    source: String,
    label: String,
    stage: String,
    model: String,
    seconds: f64,
    usd: f64,
    attempt: u32,
    outcome: CallOutcome,
    error: Option<String>,
}

#[derive(Default, Clone, Serialize)]
struct Attempts {
    calls: usize,
    retries: usize,
    replies: usize,
    rejections: usize,
    timeouts: usize,
    transport_errors: usize,
    unknown: usize,
}

impl Attempts {
    fn record(&mut self, call: &CallRow) {
        self.calls += 1;
        self.retries += usize::from(call.attempt > 0);
        match call.outcome {
            CallOutcome::Ok => self.replies += 1,
            CallOutcome::Rejected => {
                self.replies += 1;
                self.rejections += 1;
            }
            CallOutcome::Timeout => self.timeouts += 1,
            CallOutcome::Transport => self.transport_errors += 1,
            CallOutcome::Other => self.unknown += 1,
        }
    }

    fn rejection_rate(&self) -> Option<f64> {
        (self.replies > 0).then(|| 100.0 * self.rejections as f64 / self.replies as f64)
    }
}

#[derive(Default, Clone, Serialize)]
struct EditionSummary {
    edition: String,
    #[serde(flatten)]
    attempts: Attempts,
    usd: f64,
    model_seconds: f64,
    art_gen: usize,
    art_fail: usize,
    art_picks: usize,
    failed_replies: usize,
    runs: usize,
    renders: usize,
}

#[derive(Default, Clone, Serialize)]
struct StageSummary {
    stage: String,
    #[serde(flatten)]
    attempts: Attempts,
    usd: f64,
    avg_seconds: f64,
    p95_seconds: f64,
    max_seconds: f64,
}

#[derive(Clone, Serialize)]
struct CmdRow {
    ts: String,
    cmd: String,
    edition: String,
    seconds: f64,
    ok: bool,
    error: Option<String>,
}

#[derive(Serialize)]
struct StatsReport {
    editions: Vec<EditionSummary>,
    stages: Vec<StageSummary>,
    slowest_calls: Vec<CallRow>,
    top_errors: Vec<(String, usize)>,
    commands: Vec<CmdRow>,
}

fn classify_stage(label: &str, source: &str) -> String {
    let lower = label.to_lowercase();
    if source == "capture" {
        return "capture".to_string();
    }
    for (needle, name) in [
        (" trim", "trim"),
        (" emdash", "emdash"),
        (" figure anchors", "anchors"),
        (" card sources", "card-sources"),
        (" card", "model-card"),
        (" cleanup", "verbatim-cleanup"),
        (" write", "write"),
        ("article-labels", "labels"),
        ("author-bios", "author-bios"),
        ("front-matter", "front-matter"),
        ("endpaper", "art-endpaper"),
        ("cast", "art-cast"),
        ("translate", "translate"),
    ] {
        if lower.contains(needle) {
            return name.to_string();
        }
    }
    if source == "art" {
        return "art-briefs".to_string();
    }
    "other".to_string()
}

fn parse_call_log(
    path: &Path,
    edition: &str,
    source: &str,
    calls: &mut Vec<CallRow>,
    art_gen: &mut usize,
    art_fail: &mut usize,
) {
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if v.get("model").is_none() {
            if let Some(status) = v.get("status").and_then(|s| s.as_str()) {
                if status != "kept" {
                    *art_gen += 1;
                    if status == "failed" {
                        *art_fail += 1;
                    }
                }
            }
            continue;
        }
        let label = v
            .get("label")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string();
        let outcome = v.get("outcome").map_or(CallOutcome::Ok, |value| {
            serde_json::from_value(value.clone()).unwrap_or(CallOutcome::Other)
        });
        calls.push(CallRow {
            edition: edition.to_string(),
            source: source.to_string(),
            stage: classify_stage(&label, source),
            label,
            model: v
                .get("model")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string(),
            seconds: v
                .get("seconds")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(0.0),
            usd: v
                .get("usd")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(0.0),
            attempt: v
                .get("attempt")
                .and_then(serde_json::Value::as_u64)
                .map_or(0, |n| u32::try_from(n).unwrap_or(u32::MAX)),
            outcome,
            error: v.get("error").and_then(|s| s.as_str()).map(str::to_string),
        });
    }
}

fn dir_entries(path: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(path)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    out.sort();
    out
}

fn count_files(dir: &Path) -> usize {
    dir_entries(dir).into_iter().filter(|p| p.is_file()).count()
}

fn scan_edition(ed_dir: &Path, ed_id: &str, calls: &mut Vec<CallRow>) -> EditionSummary {
    let mut sum = EditionSummary {
        edition: ed_id.to_string(),
        ..EditionSummary::default()
    };
    let start_idx = calls.len();
    for entry in dir_entries(ed_dir) {
        let name = entry
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        if entry.is_dir() && name.starts_with("run-") {
            sum.runs += 1;
            parse_call_log(
                &entry.join("log.jsonl"),
                ed_id,
                "produce",
                calls,
                &mut sum.art_gen,
                &mut sum.art_fail,
            );
            sum.failed_replies += count_files(&entry.join("failed-replies"));
        } else if entry.is_dir() && name.starts_with("render-") {
            sum.renders += 1;
        }
    }
    let art_dir = ed_dir.join("art");
    parse_call_log(
        &art_dir.join("log.jsonl"),
        ed_id,
        "art",
        calls,
        &mut sum.art_gen,
        &mut sum.art_fail,
    );
    for round in dir_entries(&art_dir.join("rounds")) {
        if round.is_dir() {
            parse_call_log(
                &round.join("log.jsonl"),
                ed_id,
                "art",
                calls,
                &mut sum.art_gen,
                &mut sum.art_fail,
            );
            sum.failed_replies += count_files(&round.join("failed-replies"));
        }
    }
    sum.art_picks = count_files(&art_dir.join("picks"));
    for c in &calls[start_idx..] {
        sum.attempts.record(c);
        sum.usd += c.usd;
        sum.model_seconds += c.seconds;
    }
    sum.usd = round4(sum.usd);
    sum.model_seconds = round1(sum.model_seconds);
    sum
}

fn scan_events(filter: Option<&str>) -> (Vec<CmdRow>, Vec<(String, usize)>) {
    let mut cmds = Vec::new();
    let mut errs: BTreeMap<String, usize> = BTreeMap::new();
    let Ok(text) = fs::read_to_string(EVENTS_PATH) else {
        return (cmds, Vec::new());
    };
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let ed = v
            .get("edition")
            .and_then(|s| s.as_str())
            .unwrap_or("-")
            .to_string();
        if let Some(want) = filter {
            if ed != want {
                continue;
            }
        }
        if let Some(err) = v.get("error").and_then(|s| s.as_str()) {
            if !err.is_empty() {
                *errs.entry(err.to_string()).or_default() += 1;
            }
        }
        if v.get("kind").and_then(|s| s.as_str()) == Some("cmd") {
            cmds.push(CmdRow {
                ts: v
                    .get("ts")
                    .and_then(|s| s.as_str())
                    .unwrap_or("")
                    .to_string(),
                cmd: v
                    .get("cmd")
                    .and_then(|s| s.as_str())
                    .unwrap_or("")
                    .to_string(),
                edition: ed,
                seconds: v
                    .get("seconds")
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(0.0),
                ok: v
                    .get("ok")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(true),
                error: v.get("error").and_then(|s| s.as_str()).map(str::to_string),
            });
        }
    }
    let mut top_errs: Vec<(String, usize)> = errs.into_iter().collect();
    top_errs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_errs.truncate(15);
    (cmds, top_errs)
}

fn build_stages(calls: &[CallRow]) -> Vec<StageSummary> {
    let mut by_stage: BTreeMap<String, Vec<&CallRow>> = BTreeMap::new();
    for c in calls {
        by_stage.entry(c.stage.clone()).or_default().push(c);
    }
    let mut out = Vec::new();
    for (stage, rows) in by_stage {
        let mut secs: Vec<f64> = rows.iter().map(|r| r.seconds).collect();
        secs.sort_by(f64::total_cmp);
        let total_s: f64 = secs.iter().sum();
        let p95_idx = ((secs.len().saturating_sub(1)) * 95) / 100;
        let mut attempts = Attempts::default();
        for call in &rows {
            attempts.record(call);
        }
        let usd: f64 = rows.iter().map(|r| r.usd).sum();
        out.push(StageSummary {
            stage,
            attempts,
            usd: round4(usd),
            avg_seconds: round1(total_s / (rows.len().max(1) as f64)),
            p95_seconds: round1(secs.get(p95_idx).copied().unwrap_or(0.0)),
            max_seconds: round1(secs.last().copied().unwrap_or(0.0)),
        });
    }
    out.sort_by(|a, b| b.usd.total_cmp(&a.usd));
    out
}

fn collect_report(root: &Path, filter: Option<&str>) -> StatsReport {
    let mut calls = Vec::new();
    let mut editions = Vec::new();
    for entry in dir_entries(&root.join("editions")) {
        if !entry.is_dir() {
            continue;
        }
        let ed_id = entry
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        if let Some(want) = filter {
            if ed_id != want {
                continue;
            }
        }
        let sum = scan_edition(&entry, &ed_id, &mut calls);
        if sum.attempts.calls > 0 || sum.art_gen > 0 || sum.renders > 0 {
            editions.push(sum);
        }
    }
    if filter.is_none() {
        let mut dummy_gen = 0;
        let mut dummy_fail = 0;
        parse_call_log(
            &root.join(".magazine/capture/log.jsonl"),
            "capture",
            "capture",
            &mut calls,
            &mut dummy_gen,
            &mut dummy_fail,
        );
    }
    let stages = build_stages(&calls);
    let mut slowest = calls;
    slowest.sort_by(|a, b| b.seconds.total_cmp(&a.seconds));
    slowest.truncate(20);
    let (commands, mut top_errors) = scan_events(filter);
    for c in &slowest {
        if let Some(err) = &c.error {
            if !top_errors.iter().any(|(e, _)| e == err) {
                top_errors.push((err.clone(), 1));
            }
        }
    }
    StatsReport {
        editions,
        stages,
        slowest_calls: slowest,
        top_errors,
        commands,
    }
}

fn print_editions(editions: &[EditionSummary]) {
    println!(
        "{:<10} {:>6} {:>7} {:>9} {:>8} {:>11} {:>7} {:>6} {:>6}",
        "edition", "calls", "retries", "usd", "llm_min", "art(fail)", "picks", "fails", "rends"
    );
    let mut tot = EditionSummary {
        edition: "TOTAL".to_string(),
        ..EditionSummary::default()
    };
    for e in editions {
        println!(
            "{:<10} {:>6} {:>7} {:>8.2} {:>8.1} {:>6}({:>3}) {:>7} {:>6} {:>6}",
            e.edition,
            e.attempts.calls,
            e.attempts.retries,
            e.usd,
            e.model_seconds / 60.0,
            e.art_gen,
            e.art_fail,
            e.art_picks,
            e.failed_replies,
            e.renders
        );
        tot.attempts.calls += e.attempts.calls;
        tot.attempts.retries += e.attempts.retries;
        tot.usd += e.usd;
        tot.model_seconds += e.model_seconds;
        tot.art_gen += e.art_gen;
        tot.art_fail += e.art_fail;
        tot.art_picks += e.art_picks;
        tot.failed_replies += e.failed_replies;
        tot.renders += e.renders;
    }
    if editions.len() > 1 {
        println!(
            "{:<10} {:>6} {:>7} {:>8.2} {:>8.1} {:>6}({:>3}) {:>7} {:>6} {:>6}",
            tot.edition,
            tot.attempts.calls,
            tot.attempts.retries,
            tot.usd,
            tot.model_seconds / 60.0,
            tot.art_gen,
            tot.art_fail,
            tot.art_picks,
            tot.failed_replies,
            tot.renders
        );
    }
}

fn print_stages(stages: &[StageSummary]) {
    println!(
        "\n{:<18} {:>6} {:>7} {:>6} {:>9} {:>7} {:>7} {:>7}",
        "stage", "calls", "retries", "rej", "usd", "avg_s", "p95_s", "max_s"
    );
    for s in stages {
        println!(
            "{:<18} {:>6} {:>7} {:>6} {:>8.2} {:>7.1} {:>7.1} {:>7.1}",
            s.stage,
            s.attempts.calls,
            s.attempts.retries,
            s.attempts.rejections,
            s.usd,
            s.avg_seconds,
            s.p95_seconds,
            s.max_seconds
        );
    }
}

fn print_slow(report: &StatsReport) {
    println!("\nSlowest calls:");
    for c in &report.slowest_calls {
        println!(
            "  {:>6.1}s  ${:>6.2}  a{}  {:<8}  [{}] {}",
            c.seconds, c.usd, c.attempt, c.edition, c.model, c.label
        );
    }
    if !report.commands.is_empty() {
        let mut cmds = report.commands.clone();
        cmds.sort_by(|a, b| b.seconds.total_cmp(&a.seconds));
        println!("\nSlowest commands (events.jsonl):");
        for c in cmds.iter().take(15) {
            let tag = if c.ok { "ok" } else { "ERR" };
            println!(
                "  {:>6.1}s  {:<3}  {:<10}  {:<8}  {}",
                c.seconds, tag, c.cmd, c.edition, c.ts
            );
        }
    }
}

fn print_gates(report: &StatsReport) {
    println!("\nGate retries & rejections by stage:");
    for s in &report.stages {
        let a = &s.attempts;
        if a.retries > 0
            || a.rejections > 0
            || a.timeouts > 0
            || a.transport_errors > 0
            || a.unknown > 0
        {
            let rate = a
                .rejection_rate()
                .map_or_else(|| "n/a".to_string(), |pct| format!("{pct:.1}%"));
            println!(
                "  {:<18} attempts={} retries={} rejected={}/{} replies ({rate}) timeouts={} transport={} unknown={}  USD {:.2}",
                s.stage,a.calls,a.retries,a.rejections,a.replies,a.timeouts,a.transport_errors,a.unknown,s.usd
            );
        }
    }
    if !report.top_errors.is_empty() {
        println!("\nTop recorded errors:");
        for (err, count) in &report.top_errors {
            println!("  {count:>4}x  {err}");
        }
    }
}

pub fn run(args: &StatsArgs) -> Result<i32> {
    let report = collect_report(Path::new("."), args.edition.as_deref());
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(0);
    }
    if !args.slow && !args.gates {
        print_editions(&report.editions);
        print_stages(&report.stages);
    }
    if args.slow {
        print_slow(&report);
    }
    if args.gates {
        print_gates(&report);
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_stage_buckets_pipeline_labels() {
        assert_eq!(classify_stage("foo write", "produce"), "write");
        assert_eq!(classify_stage("foo trim1", "produce"), "trim");
        assert_eq!(classify_stage("foo emdash1", "produce"), "emdash");
        assert_eq!(classify_stage("foo figure anchors", "produce"), "anchors");
        assert_eq!(classify_stage("author-bios", "produce"), "author-bios");
        assert_eq!(classify_stage("any", "capture"), "capture");
        assert_eq!(classify_stage("briefs", "art"), "art-briefs");
    }

    #[test]
    fn retries_and_rejections_count_different_events() {
        let dir = std::env::temp_dir().join(format!("mag-attempts-{}", std::process::id()));
        let run = dir.join("editions/099/run-a");
        fs::create_dir_all(&run).unwrap();
        let log = [(0,"rejected"),(1,"rejected"),(2,"ok"),(0,"transport"),(1,"timeout")]
            .iter().map(|(attempt,outcome)|serde_json::json!({"label":"a write","model":"opus","attempt":attempt,"outcome":outcome}).to_string())
            .collect::<Vec<_>>().join("\n");
        fs::write(run.join("log.jsonl"), log).unwrap();
        let report = collect_report(&dir, Some("099"));
        let ed = &report.editions[0];
        let stage = &report.stages[0];
        assert_eq!((ed.attempts.retries, ed.attempts.rejections), (3, 2));
        assert_eq!((stage.attempts.retries, stage.attempts.rejections), (3, 2));
        assert_eq!(
            (stage.attempts.timeouts, stage.attempts.transport_errors),
            (1, 1)
        );
        assert_eq!(stage.attempts.rejection_rate().map(round1), Some(66.7));
        assert_eq!(Attempts::default().rejection_rate(), None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn collect_report_reads_historical_logs_and_art_counts() {
        let dir = std::env::temp_dir().join(format!("mag-obs-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let run_dir = dir.join("editions/099/run-1");
        let round_dir = dir.join("editions/099/art/rounds/r1");
        let picks_dir = dir.join("editions/099/art/picks");
        fs::create_dir_all(&run_dir).unwrap();
        fs::create_dir_all(&round_dir).unwrap();
        fs::create_dir_all(&picks_dir).unwrap();
        fs::write(
            run_dir.join("log.jsonl"),
            "{\"label\":\"a write\",\"model\":\"opus\",\"seconds\":20.0,\"usd\":0.30,\"attempt\":0,\"outcome\":\"ok\"}\n\
             {\"label\":\"a trim1\",\"model\":\"opus\",\"seconds\":10.0,\"usd\":0.20,\"attempt\":1,\"outcome\":\"ok\"}\n\
             {\"label\":\"a write\",\"model\":\"opus\",\"seconds\":12.0,\"usd\":0.15,\"attempt\":0,\"outcome\":\"rejected\",\"error\":\"bad fence\"}\n",
        )
        .unwrap();
        fs::write(
            round_dir.join("log.jsonl"),
            "{\"label\":\"cover v1\",\"seconds\":5.0,\"status\":\"ok\",\"error\":null}\n\
             {\"label\":\"cover v2\",\"seconds\":4.0,\"status\":\"failed\",\"error\":\"edge band\"}\n",
        )
        .unwrap();
        fs::write(picks_dir.join("cover.jpg"), b"jpg").unwrap();

        let report = collect_report(&dir, Some("099"));
        assert_eq!(report.editions.len(), 1);
        let ed = &report.editions[0];
        assert_eq!(ed.attempts.calls, 3);
        assert_eq!(ed.attempts.retries, 1);
        assert_eq!(ed.attempts.rejections, 1);
        assert_eq!(ed.art_gen, 2);
        assert_eq!(ed.art_fail, 1);
        assert_eq!(ed.art_picks, 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
