use crate::caller::{write_atomic, Caller, ModelSpec};
use crate::model::kinds::ContentMode;
use crate::model::records::MAX_ARTICLE_FIGURES;
use crate::model::shared::{parse_yaml, read_spec};
use crate::model::spec::{EditionFile, SourceRecord};
use crate::util::{parallel, prompts_path, read};
use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::LazyLock;
use std::time::Instant;

#[derive(clap::Args)]
pub struct ProduceArgs {
    pub plan: PathBuf,
    #[arg(long, help = "Existing run dir; pieces with final.md are skipped")]
    pub resume: Option<PathBuf>,
    #[arg(long, help = "Comma-separated article ids")]
    pub only: Option<String>,
    #[arg(
        long,
        help = "Rewrite selected pieces even when final.md already exists in --resume"
    )]
    pub rewrite: bool,
    #[arg(long = "writer-model", default_value = "opus")]
    pub writer_model: String,
    #[arg(
        long = "redraft-front-matter",
        help = "Reject the current title and back cover (kept in edition.yaml as comments the drafter must avoid) and draft new front matter"
    )]
    pub redraft_front_matter: bool,
    #[arg(
        long = "redraft-bios",
        requires = "resume",
        help = "Redraft every author_note in edition.yaml from the sources and stop; no article is written"
    )]
    pub redraft_bios: bool,
}

static IMAGE_LINE: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"^\s*!\[[^\]]*\]\([^)]*\)\s*$").unwrap());

static BARE_LINK: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"^\s*(?:<?(https?://\S+?)>?|\[(https?://[^\]\s]+)\]\((https?://[^)\s]+)\))\s*$",
    )
    .unwrap()
});

fn is_bare_link(line: &str) -> bool {
    BARE_LINK.captures(line).is_some_and(|c| {
        c.get(1).is_some() || c.get(2).map(|m| m.as_str()) == c.get(3).map(|m| m.as_str())
    })
}

pub const INLINE_PREAMBLE: &str = "You are running non-interactively with NO file access and NO tools. Every\ndocument you need is inlined below. If an included instruction tells you to\nread a file or path, the content of that file is already included here;\nnever claim to have read anything that is not inlined.";

pub(crate) fn section(title: &str, body: &str) -> String {
    format!("\n\n========== {title} ==========\n\n{}\n", body.trim())
}

fn writer_prompt_file(mode: ContentMode) -> Result<&'static str> {
    match mode {
        ContentMode::Article | ContentMode::ModelCard => Ok("article.md"),
        ContentMode::InANutshell => Ok("in-a-nutshell.md"),
        ContentMode::KeyIdeas => Ok("key-ideas.md"),
        ContentMode::Explainer => Ok("explainer.md"),
        ContentMode::Guide => Ok("guide.md"),
        ContentMode::Map => Ok("map.md"),
        ContentMode::Brief => Ok("brief.md"),
        ContentMode::Verbatim => bail!("content_mode 'verbatim' has no writer prompt"),
    }
}

fn content_mode(article: &serde_norway::Value) -> Result<ContentMode> {
    let mode = article
        .get("content_mode")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("article missing content_mode"))?;
    ContentMode::parse(mode).map_err(|e| anyhow!("content_mode {e}"))
}

fn source_text(source_id: &str) -> Result<String> {
    let path = PathBuf::from("library/sources")
        .join(source_id)
        .join("article.md");
    if !path.exists() {
        bail!(
            "no captured article for source '{source_id}' at {}",
            path.display()
        );
    }
    read(&path)
}

fn unique_at(text: &str, marker: &str) -> Result<usize> {
    match text
        .match_indices(marker)
        .map(|(i, _)| i)
        .collect::<Vec<_>>()[..]
    {
        [at] => Ok(at),
        ref hits => bail!(
            "source_range marker {marker:?} must occur exactly once, found {}",
            hits.len()
        ),
    }
}

fn ranged(text: String, range: Option<&serde_norway::Value>) -> Result<String> {
    let Some(range) = range else {
        return Ok(text);
    };
    let marker = |k: &str| range.get(k).and_then(|v| v.as_str());
    let begin = marker("begin").ok_or_else(|| anyhow!("source_range needs a begin marker"))?;
    let start = unique_at(&text, begin)?;
    let stop = match marker("end") {
        Some(end) => {
            let stop = unique_at(&text, end)?;
            if stop <= start {
                bail!("source_range end {end:?} comes before begin {begin:?}");
            }
            stop
        }
        None => text.len(),
    };
    Ok(text[start..stop].trim_end().to_string() + "\n")
}

fn ranged_source(source_id: &str, range: Option<&serde_norway::Value>) -> Result<String> {
    ranged(source_text(source_id)?, range)
}

fn value_to_string(v: &serde_norway::Value) -> Option<String> {
    match v {
        serde_norway::Value::String(s) => Some(s.clone()),
        serde_norway::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn sources_block(sources: &[(String, String)]) -> String {
    if sources.is_empty() {
        return String::new();
    }
    let mut out = String::from("<sources>\n");
    for (_sid, text) in sources {
        out += "\n";
        out += text.trim();
        out += "\n";
    }
    out += "\n</sources>\n\n";
    out
}

fn issue_articles_block(issue_articles: &[(usize, String, String)]) -> String {
    if issue_articles.is_empty() {
        return String::new();
    }
    let mut out = String::from("<issue_articles>\n");
    for (num, title, body) in issue_articles {
        out += &format!("\n# {num}. {title}\n\n{}\n", body.trim());
    }
    out += "\n</issue_articles>\n\n";
    out
}

fn editorial_notes_block(edition_notes: Option<&str>, article: &serde_norway::Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(n) = edition_notes.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(format!("Issue notes:\n{n}"));
    }
    for key in ["angle", "notes"] {
        if let Some(n) = article
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            parts.push(format!("Article {key}:\n{n}"));
        }
    }
    if parts.is_empty() {
        return String::new();
    }
    format!(
        "<editorial_notes>\n{}\n</editorial_notes>\n\n",
        parts.join("\n\n")
    )
}

fn writer_prompt(
    article: &serde_norway::Value,
    sources: &[(String, String)],
    edition_notes: Option<&str>,
    issue_articles: &[(usize, String, String)],
) -> Result<String> {
    let file = writer_prompt_file(content_mode(article)?)?;
    fill_prompt(
        &read(&prompts_path(file))?,
        file,
        article,
        sources,
        edition_notes,
        issue_articles,
    )
}

fn fill_prompt(
    template: &str,
    file: &str,
    article: &serde_norway::Value,
    sources: &[(String, String)],
    edition_notes: Option<&str>,
    issue_articles: &[(usize, String, String)],
) -> Result<String> {
    let mut prompt = template.trim().to_string();
    if let Some(title) = article.get("title").and_then(|v| v.as_str()) {
        prompt = prompt.replace("{topic}", title);
    }
    if prompt.contains("{topic}") {
        bail!("prompts/{file} needs a topic but the article row has no title");
    }
    Ok(sources_block(sources)
        + &issue_articles_block(issue_articles)
        + &editorial_notes_block(edition_notes, article)
        + &prompt
        + "\n")
}

fn strip_frontmatter(text: &str) -> &str {
    let Some(rest) = text.strip_prefix("---\n") else {
        return text;
    };
    match rest.split_once("\n---\n") {
        Some((_, body)) => body,
        None => text,
    }
}

const ARTICLE_MAX_WORDS: usize = 1450;
const BRIEF_MAX_WORDS: usize = 150;
const GUIDE_MAX_WORDS: usize = 1650;

fn max_words(mode: ContentMode) -> usize {
    match mode {
        ContentMode::Brief => BRIEF_MAX_WORDS,
        ContentMode::Guide | ContentMode::Map => GUIDE_MAX_WORDS,
        _ => ARTICLE_MAX_WORDS,
    }
}

fn is_bold_label(line: &str) -> bool {
    let t = line.trim();
    let Some(inner) = t.strip_prefix("**").and_then(|s| s.strip_suffix("**")) else {
        return false;
    };
    !inner.is_empty()
        && !inner.contains('*')
        && inner.split_whitespace().count() <= 8
        && !inner.ends_with(['.', ':', '!', '?', ','])
}

fn normalize_bold_labels(body: &str) -> String {
    let lines: Vec<&str> = body.lines().collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    for (i, line) in lines.iter().enumerate() {
        let alone = (i == 0 || lines[i - 1].trim().is_empty())
            && (i + 1 == lines.len() || lines[i + 1].trim().is_empty());
        if alone && is_bold_label(line) {
            let inner = line
                .trim()
                .trim_start_matches("**")
                .trim_end_matches("**")
                .trim();
            out.push(format!("## {inner}"));
        } else {
            out.push(line.to_string());
        }
    }
    out.join("\n")
}

fn extract_body(reply: &str, label: &str) -> Result<String> {
    let normalized = normalize_bold_labels(reply.trim());
    let mut body = normalized.as_str();
    while body.starts_with('#') {
        body = body
            .split_once('\n')
            .map_or("", |(_, rest)| rest)
            .trim_start();
    }
    if body.is_empty() {
        bail!("{label}: reply was empty");
    }
    Ok(format!("{}\n", body.trim_end()))
}

fn allows_invented_code(mode: ContentMode) -> bool {
    matches!(
        mode,
        ContentMode::Guide | ContentMode::Map | ContentMode::Explainer
    )
}

fn validate_manuscript_rules(
    body: &str,
    sources: &[(String, String)],
    mode: ContentMode,
    label: &str,
) -> Result<(usize, usize)> {
    let mut in_fence = false;
    let mut fence_lines: Vec<&str> = Vec::new();
    let mut total_blocks = 0;
    let mut invented_blocks = 0;
    if mode == ContentMode::Brief && body.trim().contains("\n\n") {
        bail!("{label}: a brief is one paragraph; join it into a single paragraph with no blank lines");
    }
    for line in body.lines() {
        if line.starts_with("```") {
            if in_fence {
                let code = fence_lines.join("\n");
                if !code.trim().is_empty() {
                    total_blocks += 1;
                    if !sources.iter().any(|(_, src)| src.contains(&code)) {
                        invented_blocks += 1;
                        if !allows_invented_code(mode) {
                            bail!(
                                "{label}: fenced code block is not a contiguous exact run of any captured source; copy code verbatim or drop the block whole"
                            );
                        }
                    }
                }
                fence_lines.clear();
            }
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            fence_lines.push(line);
        } else if line.contains("[^") {
            bail!("{label}: CommonMark footnote syntax ([^...]) is forbidden in manuscripts");
        }
    }
    Ok((total_blocks, invented_blocks))
}

const TRIM_PASSES: usize = 3;

fn weighted_words(body: &str, heading_cost: usize) -> usize {
    let headings = body.lines().filter(|l| l.starts_with("## ")).count();
    body.split_whitespace().count() + headings * heading_cost
}

fn fit_to_budget(
    ctx: &WriteCtx<'_>,
    piece_id: &str,
    mode: ContentMode,
    prompt: &str,
    mut body: String,
    max: usize,
    sources: &[(String, String)],
) -> Result<(String, usize)> {
    for pass in 1..=TRIM_PASSES {
        let weighted = weighted_words(&body, 0);
        if weighted <= max {
            return Ok((body, pass - 1));
        }
        let words = body.split_whitespace().count();
        let label = format!("{piece_id} trim{pass}");

        let ask = max - max / 8;
        let trim_prompt = format!(
            "{prompt}\n\n========== your draft ({words} words) ==========\n\n{body}\n\
             \nThe print budget is {ask} words. Write the piece again \
             within the budget: cut whole paragraphs or sections rather than \
             compressing every sentence. Reply with the piece only, no notes about \
             what you cut."
        );
        let parse_label = label.clone();
        body = ctx
            .caller
            .call_with_parse(&label, ctx.writer_model, &trim_prompt, |r| {
                let parsed = extract_body(r, &parse_label)?;
                validate_manuscript_rules(&parsed, sources, mode, &parse_label)?;
                Ok(parsed)
            })?;
    }
    let weighted = weighted_words(&body, 0);
    if weighted > max {
        bail!("{piece_id}: still {weighted} weighted words after {TRIM_PASSES} trim passes (budget {max})");
    }
    Ok((body, TRIM_PASSES))
}

fn em_dash_violations(body: &str, sources: &[(String, String)]) -> Vec<String> {
    let mut violations = Vec::new();
    let mut in_fence = false;
    for line in body.lines() {
        if line.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence || !line.contains('\u{2014}') {
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        let verbatim = chars
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == '\u{2014}')
            .all(|(i, _)| em_dash_verbatim(&chars, i, sources));
        if !verbatim {
            violations.push(line.trim().to_string());
        }
    }
    violations
}

fn em_dash_verbatim(chars: &[char], i: usize, sources: &[(String, String)]) -> bool {
    const W: usize = 25;
    let len = chars.len();
    if len <= W {
        let whole: String = chars.iter().collect();
        return sources.iter().any(|(_, t)| t.contains(whole.trim()));
    }
    let lo = i.saturating_sub(W - 1);
    let hi = i.min(len - W);
    (lo..=hi).any(|start| {
        let w: String = chars[start..start + W].iter().collect();
        sources.iter().any(|(_, t)| t.contains(w.as_str()))
    })
}

const EM_DASH_PASSES: usize = 2;

fn fix_em_dashes(
    caller: &Caller,
    writer_model: &ModelSpec,
    piece_id: &str,
    prompt: &str,
    mut body: String,
    sources: &[(String, String)],
) -> Result<(String, usize)> {
    for pass in 1..=EM_DASH_PASSES {
        let violations = em_dash_violations(&body, sources);
        if violations.is_empty() {
            return Ok((body, pass - 1));
        }
        let listed = violations
            .iter()
            .map(|l| format!("  {l}"))
            .collect::<Vec<_>>()
            .join("\n");
        let label = format!("{piece_id} emdash{pass}");
        let fix_prompt = format!(
            "{prompt}\n\n========== your draft ==========\n\n{body}\n\
             \nThe draft prints the em dash character (U+2014) in sentences of your own. \
             This magazine never prints an em dash outside a verbatim quotation from the \
             source. Rewrite the piece with those sentences repunctuated using a comma, \
             colon, semicolon, or period, changing nothing else. The offending lines:\n\
             {listed}\nReply with the piece only."
        );
        let parse_label = label.clone();
        let floor = body.split_whitespace().count() * 9 / 10;
        body = caller.call_with_parse(&label, writer_model, &fix_prompt, |r| {
            keeps_words(extract_body(r, &parse_label)?, floor)
        })?;
    }
    let violations = em_dash_violations(&body, sources);
    if !violations.is_empty() {
        bail!(
            "{piece_id}: em dash outside verbatim source text after {EM_DASH_PASSES} fix passes:\n{}",
            violations.join("\n")
        );
    }
    Ok((body, EM_DASH_PASSES))
}

fn keeps_words(body: String, floor: usize) -> Result<String> {
    let words = body.split_whitespace().count();
    if words < floor {
        bail!("the reply has {words} words where the repunctuated draft needs at least {floor}; reply with the whole piece");
    }
    Ok(body)
}

fn verbatim_body(sources: &[(String, String)]) -> Result<String> {
    let [(_, text)] = sources else {
        bail!(
            "verbatim mode requires exactly one source, got {}",
            sources.len()
        );
    };
    let (preface, text) = heading_preface(text);
    let mut lines = text.lines().skip_while(|l| l.trim().is_empty()).peekable();
    let title = lines
        .peek()
        .filter(|_| preface.is_none())
        .and_then(|l| l.strip_prefix("# "))
        .map(|t| t.trim().to_lowercase());
    if title.is_some() {
        lines.next();
        while lines.peek().is_some_and(|l| l.trim().is_empty()) {
            lines.next();
        }
        if lines.peek().is_some_and(|l| is_byline(l)) {
            lines.next();
        }
    }
    let repeats_title = |l: &str| {
        let heading = l.strip_prefix("## ").or_else(|| l.strip_prefix("### "));
        title
            .as_deref()
            .is_some_and(|t| heading.is_some_and(|h| h.trim().to_lowercase() == t))
    };
    let mut body: Vec<&str> = lines
        .filter(|l| !IMAGE_LINE.is_match(l) && !is_bare_link(l) && !repeats_title(l))
        .skip_while(|l| l.trim().is_empty())
        .collect();
    if preface.is_none() && body.first().is_some_and(|l| l.starts_with('#')) {
        body.remove(0);
    }
    let body = preface.map_or_else(
        || body.join("\n"),
        |p| format!("{p}\n\n{}", body.join("\n")),
    );
    Ok(BLANK_RUN.replace_all(body.trim(), "\n\n\n").into_owned() + "\n")
}

fn heading_preface(text: &str) -> (Option<String>, &str) {
    let mut rest = text.trim_start();
    let mut run = Vec::new();
    let mut last = rest;
    while let Some(line) = rest.lines().next().and_then(|l| l.strip_prefix("# ")) {
        run.push(line.trim());
        last = rest;
        rest = rest[rest.find('\n').unwrap_or(rest.len())..].trim_start();
    }
    match run.len() {
        0..=2 => (None, text),
        n => (Some(run[..n - 1].join("\\\n")), last),
    }
}

const CLEANUP_HEAD_BLOCKS: usize = 3;
const CLEANUP_MAX_SHARE: f64 = 0.15;

fn blocks(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut fenced = false;
    for line in body.lines() {
        fenced ^= line.trim_start().starts_with("```");
        if line.trim().is_empty() && !fenced {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        if !cur.is_empty() {
            cur.push('\n');
        }
        cur.push_str(line);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn parse_cuts(reply: &str, blocks: &[String]) -> Result<Vec<usize>> {
    if reply.trim().trim_matches('`').eq_ignore_ascii_case("none") {
        return Ok(Vec::new());
    }
    let mut cuts = reply
        .lines()
        .filter_map(|l| l.split_once('|'))
        .map(|(n, _)| {
            let n = n.trim().trim_matches(['[', ']']);
            n.parse::<usize>()
                .ok()
                .filter(|&n| (1..=blocks.len()).contains(&n))
                .ok_or_else(|| anyhow!("'{n}' is not a block number"))
        })
        .collect::<Result<Vec<_>>>()?;
    if cuts.is_empty() {
        bail!("reply `none` or one `N | reason` line per block to cut");
    }
    cuts.sort_unstable();
    cuts.dedup();
    let tail = cuts
        .iter()
        .rev()
        .zip((1..=blocks.len()).rev())
        .take_while(|(c, b)| **c == *b)
        .count();
    let stray: Vec<&usize> = cuts[..cuts.len() - tail]
        .iter()
        .filter(|&&n| n > CLEANUP_HEAD_BLOCKS)
        .collect();
    if !stray.is_empty() {
        bail!("blocks {stray:?} sit mid-article; cut only among the first {CLEANUP_HEAD_BLOCKS} blocks or a run that ends the article");
    }
    if let Some(n) = cuts.iter().find(|&&n| blocks[n - 1].contains("```")) {
        bail!("block {n} holds code; never cut code");
    }
    let words = |b: &String| b.split_whitespace().count();
    let cut: usize = cuts.iter().map(|&n| words(&blocks[n - 1])).sum();
    let total: usize = blocks.iter().map(words).sum();
    if cut as f64 > total as f64 * CLEANUP_MAX_SHARE {
        bail!("the cuts remove {cut} of {total} words; cut only what is not part of the article");
    }
    Ok(cuts)
}

fn verbatim_cleanup(caller: &Caller, piece_id: &str, body: &str) -> Result<String> {
    let blocks = blocks(body);
    let numbered: String = blocks
        .iter()
        .enumerate()
        .map(|(i, b)| format!("[{}]\n{b}\n\n", i + 1))
        .collect();
    let prompt = format!(
        "{INLINE_PREAMBLE}\n\n{}\n\n{}",
        read(&prompts_path("verbatim-cleanup.md"))?,
        section("article", &numbered)
    );
    let cuts = caller.call_with_parse(
        &format!("{piece_id} cleanup"),
        &ModelSpec::parse("sonnet")?,
        &prompt,
        |reply| parse_cuts(reply, &blocks),
    )?;
    for &n in &cuts {
        let first: String = blocks[n - 1].chars().take(70).collect();
        println!("  {piece_id}: cut block {n}: {}", first.replace('\n', " "));
    }
    let kept: Vec<&str> = blocks
        .iter()
        .enumerate()
        .filter(|(i, _)| !cuts.contains(&(i + 1)))
        .map(|(_, b)| b.as_str())
        .collect();
    Ok(kept.join("\n\n") + "\n")
}

fn is_byline(line: &str) -> bool {
    let words = line.split_whitespace().count();
    line.len() < 240
        && (line.starts_with("By:")
            || line.starts_with("By ")
            || line.contains(" \u{b7} ")
            || (words <= 6
                && !line.ends_with(['.', '?', '!', ':'])
                && !line.starts_with(['*', '#', '>', '-', '`', '!', '[', '|'])))
}

fn article_frontmatter(article: &serde_norway::Value) -> Result<String> {
    let mode = content_mode(article)?.as_str();
    let source_ids = article
        .get("source_ids")
        .and_then(|v| v.as_sequence())
        .ok_or_else(|| anyhow!("article missing source_ids"))?;
    let mut out = String::from("---\nsource_ids:\n");
    for sid in source_ids {
        let sid = sid
            .as_str()
            .ok_or_else(|| anyhow!("non-string source id"))?;
        out += &format!("- {sid}\n");
    }
    out += &format!(
        "content_mode: {mode}\nlabel: {}\n---\n\n",
        mode.to_uppercase().replace('_', " ")
    );
    Ok(out)
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
struct PieceStatus {
    piece: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    words: usize,
    #[serde(default)]
    draft_words: usize,
    #[serde(default)]
    trim_passes: usize,
    #[serde(default)]
    em_dash_fixes: usize,
    #[serde(default)]
    code_blocks: usize,
    #[serde(default)]
    invented_code_blocks: usize,
    state: String,
}

struct WriteCtx<'a> {
    caller: &'a Arc<Caller>,
    run_dir: &'a Path,
    writer_model: &'a ModelSpec,
    edition_notes: Option<&'a str>,
    issue_articles: &'a [(usize, String, String)],
    rewrite: bool,
}

fn produce_piece(
    ctx: &WriteCtx<'_>,
    piece_id: &str,
    article: &serde_norway::Value,
    sources: &[(String, String)],
) -> Result<PieceStatus> {
    let status = write_piece(ctx, piece_id, article, sources)?;
    if content_mode(article)? == ContentMode::ModelCard {
        model_card(
            ctx.caller,
            &ctx.run_dir.join("articles").join(piece_id),
            piece_id,
            sources,
            ctx.writer_model,
        )?;
    }
    Ok(status)
}

fn model_card(
    caller: &Caller,
    out: &Path,
    piece_id: &str,
    sources: &[(String, String)],
    model: &ModelSpec,
) -> Result<()> {
    let ids: Vec<String> = sources.iter().map(|(id, _)| id.clone()).collect();
    let text = sources
        .iter()
        .map(|(_, t)| t.trim())
        .chain([crate::modelcard::chart_text(&ids).as_str()])
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    let family = out.join("models.json");
    let names: Vec<String> = match read(&family) {
        Ok(json) => serde_json::from_str(&json)?,
        Err(_) => {
            let names =
                crate::modelcard::launched_models(caller, &format!("{piece_id} models"), &text)?;
            write_atomic(&family, serde_json::to_string_pretty(&names)? + "\n")?;
            names
        }
    };
    let names: Vec<Option<&str>> = match names.is_empty() {
        true => vec![None],
        false => names.iter().map(|n| Some(n.as_str())).collect(),
    };
    let board = crate::eval::fetch_leaderboard().ok();
    let job = CardJob {
        caller,
        out,
        piece_id,
        sources,
        model,
        text: &text,
        board: board.as_ref(),
    };
    for (n, name) in names.into_iter().enumerate() {
        family_card(&job, n, name)?;
    }
    Ok(())
}

struct CardJob<'a> {
    caller: &'a Caller,
    out: &'a Path,
    piece_id: &'a str,
    sources: &'a [(String, String)],
    model: &'a ModelSpec,
    text: &'a str,
    board: Option<&'a crate::eval::Leaderboard>,
}

fn family_card(job: &CardJob, n: usize, name: Option<&str>) -> Result<()> {
    let CardJob {
        caller,
        out,
        piece_id,
        sources,
        model,
        text,
        board,
    } = *job;
    let path = out.join(crate::modelcard::card_file(n));
    if path.exists() {
        return Ok(());
    }
    let label = format!(
        "{piece_id} {}",
        path.file_stem().unwrap_or_default().to_string_lossy()
    );
    let mut card = crate::modelcard::write_card(caller, &label, model, text, name)?;
    if !crate::modelcard::missing(&card).is_empty() {
        let found = fetch_missing(caller, out, piece_id, &card, sources)?;
        if !found.is_empty() {
            let all = format!("{text}\n\n{found}");
            card = crate::modelcard::write_card(
                caller,
                &format!("{label}, more sources"),
                model,
                &all,
                name,
            )?;
        }
    }
    let eval_note = match crate::eval::attach(&mut card, board) {
        Some(ev) => format!(" ({} {})", ev.score, ev.index),
        None => " (eval not yet on AA; run `mag cards eval --all` once listed)".to_string(),
    };
    write_atomic(&path, serde_json::to_string_pretty(&card)? + "\n")?;
    let gaps = crate::modelcard::missing(&card);
    if gaps.is_empty() {
        println!("  {piece_id}: {} card written{eval_note}", card.name);
    } else {
        println!(
            "  {piece_id}: {} card written{eval_note}, still missing {}; capture a page that states it with `mag capture <url> --article {piece_id}`, delete {}, and produce again",
            card.name,
            gaps.join(", "),
            path.display()
        );
    }
    Ok(())
}

fn fetch_missing(
    caller: &Caller,
    out: &Path,
    piece_id: &str,
    card: &crate::modelcard::Card,
    sources: &[(String, String)],
) -> Result<String> {
    let edition = out
        .ancestors()
        .nth(3)
        .and_then(Path::file_name)
        .context("the run dir is not under editions/NNN")?
        .to_string_lossy()
        .to_string();
    let url = sources
        .first()
        .and_then(|(sid, _)| {
            read_spec::<SourceRecord>(
                &PathBuf::from("library/sources")
                    .join(sid)
                    .join("record.yaml"),
            )
            .ok()
        })
        .map(|r| r.url)
        .unwrap_or_default();
    let urls =
        match crate::modelcard::find_pages(caller, &format!("{piece_id} card sources"), card, &url)
        {
            Ok(urls) => urls,
            Err(e) => {
                println!("  {piece_id}: searching for the missing card facts failed ({e:#})");
                return Ok(String::new());
            }
        };
    for page in &urls {
        println!("  {piece_id}: capturing {page} for the missing card facts");
        let status = std::process::Command::new(std::env::current_exe()?)
            .args([
                "capture",
                page,
                "--article",
                piece_id,
                "--edition",
                &edition,
            ])
            .status()?;
        if !status.success() {
            println!("  {piece_id}: could not capture {page}; skipped");
        }
    }
    let plan: Plan = parse_yaml(&read(
        &PathBuf::from("editions").join(&edition).join("plan.yaml"),
    )?)?;
    let known: HashSet<&str> = sources.iter().map(|(sid, _)| sid.as_str()).collect();
    let added: Vec<String> = plan
        .articles
        .iter()
        .filter(|a| a.get("id").and_then(value_to_string).as_deref() == Some(piece_id))
        .filter_map(|a| a.get("source_ids").and_then(|v| v.as_sequence()).cloned())
        .flatten()
        .filter_map(|v| value_to_string(&v))
        .filter(|sid| !known.contains(sid.as_str()))
        .collect();
    if let Some(updated) = plan
        .articles
        .iter()
        .find(|a| a.get("id").and_then(value_to_string).as_deref() == Some(piece_id))
    {
        let final_path = out.join("final.md");
        if let Ok(existing) = read(&final_path) {
            if let Ok((_, body)) = crate::model::doc::split_frontmatter(&existing) {
                if let Ok(fm) = article_frontmatter(updated) {
                    let _ = write_atomic(&final_path, fm + &body);
                }
            }
        }
    }
    added
        .iter()
        .map(|sid| source_text(sid))
        .collect::<Result<Vec<_>>>()
        .map(|texts| texts.join("\n\n"))
}

fn write_piece(
    ctx: &WriteCtx<'_>,
    piece_id: &str,
    article: &serde_norway::Value,
    sources: &[(String, String)],
) -> Result<PieceStatus> {
    let out = ctx.run_dir.join("articles").join(piece_id);
    fs::create_dir_all(&out)?;
    let final_path = out.join("final.md");
    let mode = content_mode(article)?;
    if final_path.exists() && !ctx.rewrite {
        println!("  {piece_id}: final.md exists, skipping (resume)");
        return Ok(
            match read(&out.join("status.yaml"))
                .ok()
                .and_then(|t| serde_norway::from_str(&t).ok())
            {
                Some(status) => status,
                None => PieceStatus {
                    piece: piece_id.to_string(),
                    mode: mode.as_str().to_string(),
                    words: strip_frontmatter(&read(&final_path)?)
                        .split_whitespace()
                        .count(),
                    state: "written".to_string(),
                    ..PieceStatus::default()
                },
            },
        );
    }

    if mode == ContentMode::Verbatim {
        let body = verbatim_cleanup(ctx.caller, piece_id, &verbatim_body(sources)?)?;
        write_atomic(&final_path, article_frontmatter(article)? + &body)?;
        let words = body.split_whitespace().count();
        let status = PieceStatus {
            piece: piece_id.to_string(),
            mode: mode.as_str().to_string(),
            words,
            draft_words: words,
            state: "written".to_string(),
            ..PieceStatus::default()
        };
        write_atomic(out.join("status.yaml"), serde_norway::to_string(&status)?)?;
        println!("  {piece_id}: verbatim from source ({words} words)");
        return Ok(status);
    }

    let label = format!("{piece_id} write");
    let prompt = writer_prompt(article, sources, ctx.edition_notes, ctx.issue_articles)?;
    let frontmatter = article_frontmatter(article)?;
    let max_words = max_words(mode);
    let parse_label = label.clone();
    let draft = ctx
        .caller
        .call_with_parse(&label, ctx.writer_model, &prompt, |r| {
            let parsed = extract_body(r, &parse_label)?;
            validate_manuscript_rules(&parsed, sources, mode, &parse_label)?;
            Ok(parsed)
        })?;
    let draft_words = draft.split_whitespace().count();
    let (body, trim_passes) =
        fit_to_budget(ctx, piece_id, mode, &prompt, draft, max_words, sources)?;
    let (body, em_dash_fixes) = fix_em_dashes(
        ctx.caller,
        ctx.writer_model,
        piece_id,
        &prompt,
        body,
        sources,
    )?;
    let (code_blocks, invented_code_blocks) =
        validate_manuscript_rules(&body, sources, mode, &label)?;
    write_atomic(&final_path, frontmatter + &body)?;

    let status = PieceStatus {
        piece: piece_id.to_string(),
        mode: mode.as_str().to_string(),
        words: body.split_whitespace().count(),
        draft_words,
        trim_passes,
        em_dash_fixes,
        code_blocks,
        invented_code_blocks,
        state: "written".to_string(),
    };
    write_atomic(out.join("status.yaml"), serde_norway::to_string(&status)?)?;
    println!("  {piece_id}: written ({} words)", status.words);
    Ok(status)
}

#[derive(Serialize, Deserialize, Debug)]
struct Plan {
    edition: serde_norway::Value,
    articles: Vec<serde_norway::Value>,
}

pub(crate) fn yq(s: &str) -> String {
    if s.contains(['\n', '\r']) {
        serde_json::to_string(s).expect("a string serializes")
    } else {
        serde_norway::to_string(s)
            .expect("a string serializes")
            .trim_end()
            .to_string()
    }
}

struct SourceImage {
    media: String,
    alt: String,
    anchor: String,
}

fn source_images(sid: &str, range: Option<&serde_norway::Value>) -> Vec<SourceImage> {
    ranged_source(sid, range)
        .map(|text| images_in(&text))
        .unwrap_or_default()
}

fn images_in(text: &str) -> Vec<SourceImage> {
    let mut anchor = "__opener__".to_string();
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ").or(line.strip_prefix("### ")) {
            anchor = heading.trim().to_string();
        }
        let Some(rest) = line.trim_start().strip_prefix("![") else {
            continue;
        };
        let Some((alt, tail)) = rest.split_once("](") else {
            continue;
        };
        let Some((media, _)) = tail.split_once(')') else {
            continue;
        };
        if media.starts_with("media/") {
            out.push(SourceImage {
                media: media.to_string(),
                alt: alt.trim().to_string(),
                anchor: anchor.clone(),
            });
        }
    }
    out
}

fn first_sentence(text: &str) -> &str {
    text.find(". ").map_or(text, |end| &text[..=end])
}

fn figure_rows(sids: &[String], range: Option<&serde_norway::Value>, cap: usize) -> String {
    let rows: Vec<String> = sids
        .iter()
        .flat_map(|sid| {
            source_images(sid, range)
                .into_iter()
                .map(move |image| (sid, image))
        })
        .enumerate()
        .map(|(index, (sid, image))| {
            let (caption, alt) = match image.alt.as_str() {
                "" => ("TODO", "TODO"),
                alt => (first_sentence(alt), alt),
            };
            let row = format!(
                "  - id: figure-{}\n    source_id: {sid}\n    path: {}\n    caption: {}\n    \
                 alt_text: {}\n    anchor: {}\n    layout: evidence_band\n",
                index + 1,
                image.media,
                yq(caption),
                yq(alt),
                yq(&image.anchor)
            );
            match index < cap {
                true => row,
                false => row.lines().map(|l| format!("  #{}\n", &l[1..])).collect(),
            }
        })
        .collect();
    match rows.is_empty() {
        true => String::new(),
        false => format!("  figures:\n{}", rows.concat()),
    }
}

fn article_scaffold(a: &serde_norway::Value, edition_id: &str) -> Result<String> {
    let mode = content_mode(a).ok();
    let carded = mode == Some(ContentMode::ModelCard);
    let brief = mode == Some(ContentMode::Brief);
    let get = |k: &str| a.get(k).and_then(value_to_string).unwrap_or_default();
    let mut y = String::new();
    let id = get("id");
    let title = get("title");
    y += &format!(
        "- id: {}\n  title: {}\n  short_title: {}\n",
        yq(&id),
        yq(&title),
        yq(&title)
    );
    y += "  display_emphasis: TODO\n  opener_variant: stepped_title\n";
    let sids: Vec<String> = a
        .get("source_ids")
        .and_then(|v| v.as_sequence())
        .map(|s| s.iter().filter_map(value_to_string).collect())
        .unwrap_or_default();
    y += &format!(
        "  author: {}\n  author_note: {}\n  content_mode: {}\n",
        yq(&get("author")),
        match carded || brief || crate::model::manifest::is_house_byline(&get("author")) {
            true => "''",
            false => "TODO",
        },
        yq(&get("content_mode"))
    );
    y += "  source_ids:\n";
    for sid in &sids {
        y += &format!("  - {sid}\n");
    }
    y += &format!("  manuscript: editions/{edition_id}/articles/{id}.md\n");
    if let Some(ex) = a.get("extracts") {
        let mut m = serde_norway::Mapping::new();
        m.insert(serde_norway::Value::String("extracts".into()), ex.clone());
        for line in serde_norway::to_string(&serde_norway::Value::Mapping(m))?.lines() {
            y += &format!("  {line}\n");
        }
    }
    if brief {
        return Ok(y);
    }
    let verbatim = mode == Some(ContentMode::Verbatim);
    let cap = if verbatim {
        usize::MAX
    } else {
        MAX_ARTICLE_FIGURES
    };
    let figures = figure_rows(&sids, a.get("source_range"), cap);
    if !figures.is_empty() && !verbatim {
        y += "  # figures: the first three source images, captioned from their alt text, the rest commented out; three at most. layout is one of\n  # evidence_band, evidence_band_prose, adaptive_band, compact_band, column_plate, landscape_plate, full_band, rotated_plate;\n  # render enlarges small-text figures itself unless the row sets fit: keep, and tone: auto|keep|invert controls dark-image inversion.\n";
    }
    y += &figures;
    if carded {
        y += &format!("  cards:\n{}", card_row(edition_id, &id, 0));
    } else {
        y += "  opener_art:\n    path: TODO\n    alt_text: TODO\n    credit: Illustration generated for this edition.\n";
    }
    y += "  tail_art_path: TODO\n";
    Ok(y)
}

fn row_block(lines: &[String], id: &str) -> Option<(usize, usize)> {
    let start = lines.iter().position(|l| l == &format!("- id: {id}"))?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| {
            l.starts_with("- ") || l.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        })
        .map_or(lines.len(), |i| start + 1 + i);
    Some((start, end))
}

fn drop_key(block: Vec<String>, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut skipping = false;
    for line in block {
        let top_key = line.starts_with("  ")
            && line[2..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic());
        if top_key {
            skipping = line[2..].starts_with(&format!("{key}:"));
        }
        if !skipping {
            out.push(line);
        }
    }
    out
}

pub fn resync_modes(text: &str, modes: &[(String, String)]) -> (String, Vec<String>) {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let mut changed = Vec::new();
    for (id, mode) in modes {
        let Some((start, end)) = row_block(&lines, id) else {
            continue;
        };
        let block = lines[start..end].to_vec();
        let now = block
            .iter()
            .find_map(|l| l.strip_prefix("  content_mode: "))
            .unwrap_or("article")
            .to_string();
        if now == *mode {
            continue;
        }
        changed.push(format!("{id}: {now} -> {mode}"));
        if now == "brief" {
            lines.drain(start..end);
            continue;
        }
        let mut block: Vec<String> = block
            .into_iter()
            .map(|l| {
                if l.starts_with("  content_mode: ") {
                    format!("  content_mode: {mode}")
                } else {
                    l
                }
            })
            .collect();
        if mode == "brief" || mode == "key_ideas" {
            block = drop_key(block, "figures");
        }
        if mode == "brief" {
            block = drop_key(drop_key(block, "opener_art"), "tail_art_path");
        }
        lines.splice(start..end, block);
    }
    (lines.join("\n") + "\n", changed)
}

fn append_missing_articles(path: &Path, edition_id: &str, plan: &Plan) -> Result<String> {
    let modes: Vec<(String, String)> = plan
        .articles
        .iter()
        .filter_map(|a| {
            let id = a.get("id").and_then(value_to_string)?;
            Some((id, content_mode(a).ok()?.as_str().to_string()))
        })
        .collect();
    let (text, changed) = resync_modes(&read(path)?, &modes);
    if !changed.is_empty() {
        parse_yaml::<EditionFile>(&text)
            .with_context(|| format!("{} no longer parses after changing modes", path.display()))?;
        write_atomic(path, &text)?;
        println!(
            "changed modes in {}: {}",
            path.display(),
            changed.join("; ")
        );
    }
    let spec: EditionFile = parse_yaml(&text)?;
    let have: HashSet<&str> = spec.articles.iter().map(|a| a.id.as_str()).collect();
    let mut rows = String::new();
    let mut added = Vec::new();
    for a in &plan.articles {
        let id = a.get("id").and_then(value_to_string).unwrap_or_default();
        if !have.contains(id.as_str()) {
            rows += &article_scaffold(a, edition_id)?;
            added.push(id);
        }
    }
    if added.is_empty() {
        return Ok(format!(
            "{} already lists every plan article",
            path.display()
        ));
    }
    let lines: Vec<&str> = text.lines().collect();
    let articles_at = lines
        .iter()
        .position(|l| *l == "articles:")
        .ok_or_else(|| anyhow!("{} has no top-level articles: list", path.display()))?;
    let insert_at = lines[articles_at + 1..]
        .iter()
        .position(|l| l.chars().next().is_some_and(|c| c.is_ascii_alphabetic()))
        .map_or(lines.len(), |i| articles_at + 1 + i);
    let out = lines[..insert_at].join("\n") + "\n" + &rows + &lines[insert_at..].join("\n") + "\n";
    parse_yaml::<EditionFile>(&out)
        .with_context(|| format!("{} no longer parses after adding articles", path.display()))?;
    write_atomic(path, out)?;
    Ok(format!(
        "added {} to {} (fill their TODOs)",
        added.join(", "),
        path.display()
    ))
}

fn card_row(edition_id: &str, id: &str, n: usize) -> String {
    let file = crate::modelcard::card_file(n).replacen("card", &format!("{id}.card"), 1);
    format!("  - path: editions/{edition_id}/articles/{file}\n    art_path: TODO\n")
}

fn sync_cards(path: &Path, edition_id: &str, run_dir: &Path) -> Result<Vec<String>> {
    let spec: EditionFile = parse_yaml(&read(path)?)?;
    let mut lines: Vec<String> = read(path)?.lines().map(String::from).collect();
    let mut added = Vec::new();
    for row in spec
        .articles
        .iter()
        .filter(|a| a.content_mode == Some(ContentMode::ModelCard))
    {
        let made = (0..)
            .take_while(|n| {
                run_dir
                    .join("articles")
                    .join(&row.id)
                    .join(crate::modelcard::card_file(*n))
                    .is_file()
            })
            .count();
        if made <= row.cards.len() {
            continue;
        }
        let start = lines
            .iter()
            .position(|l| {
                l.strip_prefix("- id: ")
                    .map(|v| v.trim_matches(['\'', '"']))
                    == Some(row.id.as_str())
            })
            .ok_or_else(|| anyhow!("{} has no row for {}", path.display(), row.id))?;
        let end = lines[start + 1..]
            .iter()
            .position(|l| !l.is_empty() && !l.starts_with("  "))
            .map_or(lines.len(), |i| start + 1 + i);
        let cards_at = lines[start..end]
            .iter()
            .position(|l| l == "  cards:")
            .map(|i| start + i);
        let insert_at = cards_at.map_or(end, |at| {
            lines[at + 1..end]
                .iter()
                .position(|l| !(l.starts_with("  - ") || l.starts_with("    ")))
                .map_or(end, |i| at + 1 + i)
        });
        let mut rows: String = (row.cards.len()..made)
            .map(|n| card_row(edition_id, &row.id, n))
            .collect();
        if cards_at.is_none() {
            rows = format!("  cards:\n{rows}");
        }
        lines.splice(insert_at..insert_at, rows.lines().map(String::from));
        added.push(format!("{} ({} more)", row.id, made - row.cards.len()));
    }
    if !added.is_empty() {
        let out = lines.join("\n") + "\n";
        parse_yaml::<EditionFile>(&out)
            .with_context(|| format!("{} no longer parses after adding cards", path.display()))?;
        write_atomic(path, out)?;
    }
    Ok(added)
}

fn scaffold_edition_yaml(edition_dir: &Path, edition_id: &str, plan: &Plan) -> Result<String> {
    let path = edition_dir.join("edition.yaml");
    if path.exists() {
        return append_missing_articles(&path, edition_id, plan);
    }
    let issue_number: u32 = edition_id.trim_start_matches('0').parse().unwrap_or(0);
    let today = crate::caller::now_stamp()
        .chars()
        .take(10)
        .collect::<String>();
    let mut y = String::new();
    y += &format!(
        "# Edition {issue_number} spec, scaffolded by `mag produce` from plan.yaml.\n\
         # Title and cover copy are drafted by produce for the editor to revise; TODO marks figure and art picks.\n\
         # Art paths are filled by picking in art/showcase.html after `mag art {edition_id}`.\n\
         # Article order here is the reading order; reorder freely.\n"
    );
    y += &format!("id: '{edition_id}'\nissue_number: {issue_number}\n");
    y += "title: TODO\nsubtitle: TODO\n";
    y += &format!("publication_date: '{today}'\nstatus: draft\n");
    y += "format:\n  article_opener: illustrated_paper_spots_v1\n  typesetting: book\n";
    y += "art_direction_path: art-directions/story-led-boy-and-robot.yaml\n";
    y += "cover:\n  layout: footer_caption\n  headline: TODO\n  deck: TODO\n  back_text: TODO\n  art_path: TODO\n";
    y += "articles:\n";
    for a in &plan.articles {
        y += &article_scaffold(a, edition_id)?;
    }
    y += "tail_art_fit: contain\nclosing_plates: []\n";
    write_atomic(&path, y)?;
    Ok(format!("scaffolded {}", path.display()))
}

fn redraft_bios(run_dir: &Path, model: &ModelSpec, edition_yaml: &Path) -> Result<i32> {
    let (drafted, failed) = author_bios(&Caller::new(run_dir), model, edition_yaml, true)?;
    println!(
        "redrafted {drafted} author bios in {} (review them)",
        edition_yaml.display()
    );
    Ok(i32::from(failed > 0))
}

pub fn run(args: &ProduceArgs) -> Result<i32> {
    let plan_path = args.plan.as_path();
    let resume = args.resume.clone();
    let only_set: Option<HashSet<String>> = args
        .only
        .as_ref()
        .map(|s| s.split(',').map(|x| x.trim().to_string()).collect());
    let only = only_set.as_ref();
    let writer_model = &ModelSpec::parse(&args.writer_model)?;
    let plan_text = read(plan_path)?;
    let plan: Plan = serde_norway::from_str(&plan_text).context("parsing plan.yaml")?;
    let edition_id = plan
        .edition
        .get("id")
        .and_then(value_to_string)
        .ok_or_else(|| anyhow!("plan.edition.id missing or not a string/number"))?;

    let edition_dir = plan_path.parent().map(PathBuf::from).unwrap_or_default();
    if args.redraft_front_matter {
        reject_front_matter(&edition_dir.join("edition.yaml"))?;
    }
    let run_dir = match resume {
        Some(dir) => {
            fs::create_dir_all(&dir)?;
            dir
        }
        None => crate::caller::create_unique_dir(
            &edition_dir.join(format!("run-{}", crate::caller::now_stamp())),
        )?,
    };
    if args.redraft_bios {
        return redraft_bios(&run_dir, writer_model, &edition_dir.join("edition.yaml"));
    }
    write_atomic(run_dir.join("plan.yaml"), serde_norway::to_string(&plan)?)?;
    let caller = Arc::new(Caller::new(&run_dir));
    let started = Instant::now();
    println!("run dir: {}", run_dir.display());

    let edition_notes = plan
        .edition
        .get("notes")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let scaffold_plan = Plan {
        edition: plan.edition.clone(),
        articles: plan.articles.clone(),
    };
    let articles: Vec<serde_norway::Value> = plan
        .articles
        .into_iter()
        .filter(|a| match only {
            None => true,
            Some(ids) => a
                .get("id")
                .and_then(|v| v.as_str())
                .is_some_and(|s| ids.contains(s)),
        })
        .collect();

    let (statuses, failures) = write_articles(
        &caller,
        &run_dir,
        &scaffold_plan.articles,
        &articles,
        writer_model,
        edition_notes.as_deref(),
        args.rewrite,
    );

    let minutes = started.elapsed().as_secs_f64() / 60.0;
    let lines = summary_lines(
        &edition_id,
        &caller,
        minutes,
        writer_model,
        &statuses,
        &failures,
    );
    write_atomic(run_dir.join("summary.md"), lines.join("\n") + "\n")?;
    println!("\n{}", run_dir.join("summary.md").display());
    println!("{}", lines.join("\n"));

    if failures.is_empty() {
        let refreshed_plan = parse_yaml::<Plan>(&read(plan_path)?).unwrap_or(scaffold_plan);
        print_next_steps(
            &caller,
            writer_model,
            &edition_dir,
            &edition_id,
            &refreshed_plan,
            &run_dir,
        )?;
    } else {
        println!(
            "\nnext: fix the failures above, then: mag produce {} --resume {}",
            plan_path.display(),
            run_dir.display()
        );
    }

    Ok(if failures.is_empty() { 0 } else { 1 })
}

type Failures = Vec<(String, String)>;

fn article_sources(id: &str, article: &serde_norway::Value) -> Result<Vec<(String, String)>> {
    let mode = content_mode(article)?;
    let source_ids = match article.get("source_ids").and_then(|v| v.as_sequence()) {
        Some(seq) => seq.as_slice(),
        None if mode == ContentMode::Map => &[],
        None => bail!("article '{id}' missing source_ids"),
    };
    let mut sources = Vec::new();
    for sid_v in source_ids {
        let sid = sid_v
            .as_str()
            .ok_or_else(|| anyhow!("non-string source id in article '{id}'"))?
            .to_string();
        let text = ranged_source(&sid, article.get("source_range"))?;
        sources.push((sid, text));
    }
    Ok(sources)
}

fn run_batch(ctx: &WriteCtx<'_>, batch: &[serde_norway::Value]) -> (Vec<PieceStatus>, Failures) {
    let results = parallel(batch, |article| {
        let id = article
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("article missing id"))?;
        let sources = article_sources(id, article)?;
        produce_piece(ctx, id, article, &sources)
    });
    let mut statuses = Vec::new();
    let mut failures = Vec::new();
    for (article, result) in batch.iter().zip(results) {
        let id = article
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        match result {
            Ok(status) => statuses.push(status),
            Err(e) => {
                eprintln!("  FAILED {id}: {e}");
                failures.push((id, e.to_string()));
            }
        }
    }
    (statuses, failures)
}

fn collect_issue_articles(
    run_dir: &Path,
    all_articles: &[serde_norway::Value],
) -> Vec<(usize, String, String)> {
    let mut out = Vec::new();
    for (idx, article) in all_articles.iter().enumerate() {
        if content_mode(article).is_ok_and(|m| m == ContentMode::Map) {
            continue;
        }
        let Some(id) = article.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        let path = run_dir.join("articles").join(id).join("final.md");
        let Ok(raw) = read(&path) else {
            continue;
        };
        let title = article
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        out.push((idx + 1, title, strip_frontmatter(&raw).trim().to_string()));
    }
    out
}

fn write_articles(
    caller: &Arc<Caller>,
    run_dir: &Path,
    all_articles: &[serde_norway::Value],
    articles: &[serde_norway::Value],
    writer_model: &ModelSpec,
    edition_notes: Option<&str>,
    rewrite: bool,
) -> (Vec<PieceStatus>, Failures) {
    let (maps, regular): (Vec<_>, Vec<_>) = articles
        .iter()
        .cloned()
        .partition(|a| content_mode(a).is_ok_and(|m| m == ContentMode::Map));
    let reg_ctx = WriteCtx {
        caller,
        run_dir,
        writer_model,
        edition_notes,
        issue_articles: &[],
        rewrite,
    };
    let (mut statuses, mut failures) = run_batch(&reg_ctx, &regular);
    if !maps.is_empty() && failures.is_empty() {
        let issue_articles = collect_issue_articles(run_dir, all_articles);
        let map_ctx = WriteCtx {
            caller,
            run_dir,
            writer_model,
            edition_notes,
            issue_articles: &issue_articles,
            rewrite,
        };
        let (map_statuses, map_failures) = run_batch(&map_ctx, &maps);
        statuses.extend(map_statuses);
        failures.extend(map_failures);
    }
    (statuses, failures)
}

fn summary_lines(
    edition_id: &str,
    caller: &Caller,
    minutes: f64,
    writer_model: &ModelSpec,
    statuses: &[PieceStatus],
    failures: &Failures,
) -> Vec<String> {
    let mut lines = vec![
        format!("# Run summary: edition {edition_id}"),
        String::new(),
        format!(
            "- {} model calls, {}, {:.1} minutes",
            caller.calls(),
            caller.cost_label(),
            minutes
        ),
        format!("- writer `{}`", writer_model.full),
        String::new(),
        "| piece | mode | words | draft | trims | em_fixes | code (invented) |".to_string(),
        "|---|---|---:|---:|---:|---:|---:|".to_string(),
    ];
    for st in statuses {
        lines.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} ({}) |",
            st.piece,
            st.mode,
            st.words,
            st.draft_words,
            st.trim_passes,
            st.em_dash_fixes,
            st.code_blocks,
            st.invented_code_blocks
        ));
    }
    for (pid, err) in failures {
        let short: String = err.chars().take(80).collect();
        lines.push(format!(
            "| {pid} | - | **FAILED**: {short} | - | - | - | - |"
        ));
    }
    lines
}

fn front_todo(line: &str) -> Option<&'static (&'static str, &'static str)> {
    FRONT_TODOS.iter().find(|(todo, _)| line == *todo)
}

const FRONT_TODOS: [(&str, &str); 5] = [
    ("title: TODO", "title"),
    ("subtitle: TODO", "subtitle"),
    ("  headline: TODO", "title"),
    ("  deck: TODO", "subtitle"),
    ("  back_text: TODO", "back_text"),
];

static BLANK_RUN: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"\n{4,}").unwrap());

static BACK_COVER_SELF_REFERENCE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?i)\b(issue|edition|articles?|magazine|authors?|inside|pages)\b").unwrap()
});

fn front_matter_names(edition: &EditionFile) -> Vec<String> {
    edition
        .articles
        .iter()
        .flat_map(|article| {
            let authors = article
                .author
                .split([',', '&'])
                .flat_map(|part| part.split(" and "))
                .map(str::trim);
            [article.title.trim(), article.short_title.trim()]
                .into_iter()
                .chain(authors)
                .filter(|name| name.chars().count() >= 3)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

const BACK_COVER_STOPWORDS: [&str; 24] = [
    "the", "a", "an", "and", "or", "of", "to", "in", "on", "for", "it", "is", "you", "your", "its",
    "has", "have", "just", "that", "this", "with", "at", "be", "all",
];

fn content_bigrams(text: &str) -> HashSet<(String, String)> {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.to_lowercase().trim_end_matches('s').to_string())
        .filter(|w| w.len() > 1 && !BACK_COVER_STOPWORDS.contains(&w.as_str()))
        .collect();
    words
        .windows(2)
        .map(|w| (w[0].clone(), w[1].clone()))
        .collect()
}

fn past_front_matter(edition_dir: &Path) -> Vec<(String, String)> {
    let Some(root) = edition_dir.parent() else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = fs::read_dir(root)
        .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    dirs.sort();
    dirs.iter()
        .filter(|dir| dir.as_path() != edition_dir)
        .filter_map(|dir| {
            let spec: serde_norway::Value =
                serde_norway::from_str(&read(&dir.join("edition.yaml")).ok()?).ok()?;
            let title = spec["title"].as_str()?.to_string();
            let back = spec["cover"]["back_text"].as_str()?.to_string();
            (title != "TODO" && back != "TODO").then_some((title, back))
        })
        .collect()
}

fn parse_front_matter(
    reply: &str,
    names: &[String],
    past: &[(String, String)],
) -> Result<HashMap<String, String>> {
    let keys = [
        "title",
        "subtitle",
        "back_text",
        "title_options",
        "title_why",
    ];
    let drafted: HashMap<String, String> = reply
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(key, _)| keys.contains(&key.trim()))
        .map(|(key, value)| {
            let value = value.trim();
            let unquoted = serde_norway::from_str::<String>(value).unwrap_or(value.to_string());
            (key.trim().to_string(), unquoted)
        })
        .collect();
    for key in keys {
        let value = drafted.get(key).map_or("", |v| v.trim());
        if value.is_empty() || value.contains('\u{2014}') {
            bail!("front matter {key} is missing, empty, or carries an em dash");
        }
    }
    if let Some(bare) = drafted["title_options"]
        .split(" | ")
        .find(|o| !(o.trim_end().ends_with(')') && o.contains(" (")))
    {
        bail!("front matter title option {bare:?} has no explainer in parentheses");
    }
    let back = &drafted["back_text"];
    let words = back.split_whitespace().count();
    if words > 40 {
        bail!("front matter back_text runs {words} words; the budget is 40");
    }
    if let Some(word) = BACK_COVER_SELF_REFERENCE.find(back) {
        bail!(
            "front matter back_text says {:?}; it must not mention the issue, the magazine, \
             or its articles",
            word.as_str()
        );
    }
    let named = names.iter().find(|name| {
        regex::Regex::new(&format!(r"(?i)\b{}\b", regex::escape(name)))
            .is_ok_and(|pattern| pattern.is_match(back))
    });
    if let Some(name) = named {
        bail!("front matter back_text names {name:?}; it must not name an article, a title, or an author");
    }
    let drafted_pairs = content_bigrams(back);
    for (title, past_back) in past {
        if title.eq_ignore_ascii_case(drafted["title"].trim()) {
            bail!("front matter title {title:?} was already used by an earlier edition");
        }
        if let Some((a, b)) = content_bigrams(past_back)
            .intersection(&drafted_pairs)
            .next()
        {
            bail!(
                "front matter back_text echoes an earlier back cover ({a} {b}: {past_back:?}); \
                 write a different idea in different words"
            );
        }
    }
    Ok(drafted)
}

const REJECTED_TITLE: &str = "# rejected title: ";
const TITLE_WHY: &str = "# why this title: ";
const TITLE_OPTIONS: &str = "# other title directions:";
const TITLE_OPTION: &str = "#   - ";
const REJECTED_BACK: &str = "# rejected back_text: ";

fn reject_front_matter(edition_yaml: &Path) -> Result<()> {
    let text = read(edition_yaml)?;
    let spec: serde_norway::Value = serde_norway::from_str(&text)?;
    let mut out = format!(
        "{REJECTED_TITLE}{}\n{REJECTED_BACK}{}\n",
        spec["title"].as_str().unwrap_or_default(),
        spec["cover"]["back_text"].as_str().unwrap_or_default()
    );
    for line in text.lines().filter(|l| {
        ![TITLE_WHY, TITLE_OPTIONS, TITLE_OPTION]
            .iter()
            .any(|p| l.starts_with(p))
    }) {
        let todo = FRONT_TODOS
            .iter()
            .find(|(todo, _)| line.starts_with(&todo[..todo.len() - 4]));
        out += &todo.map_or(line.to_string(), |(todo, _)| (*todo).to_string());
        out += "\n";
    }
    write_atomic(edition_yaml, out)
}

fn rejected_front_matter(text: &str) -> Vec<(String, String)> {
    let titles = text.lines().filter_map(|l| l.strip_prefix(REJECTED_TITLE));
    let backs = text.lines().filter_map(|l| l.strip_prefix(REJECTED_BACK));
    titles
        .zip(backs)
        .map(|(t, b)| (t.to_string(), b.to_string()))
        .collect()
}

fn front_matter(
    caller: &Caller,
    model: &ModelSpec,
    edition_yaml: &Path,
    run_dir: &Path,
) -> Result<bool> {
    let text = read(edition_yaml)?;
    if !text.lines().any(|line| front_todo(line).is_some()) {
        return Ok(false);
    }
    let edition: EditionFile = parse_yaml(&text)?;
    let finals = edition
        .articles
        .iter()
        .map(|article| {
            let body = read(&run_dir.join("articles").join(&article.id).join("final.md"))?;
            Ok(section(&article.title, strip_frontmatter(&body)))
        })
        .collect::<Result<Vec<_>>>()?
        .join("\n");
    let mut past = edition_yaml
        .parent()
        .map(past_front_matter)
        .unwrap_or_default();
    past.extend(rejected_front_matter(&text));
    let printed: String = past
        .iter()
        .map(|(title, back)| format!("title: {title}\nback_text: {back}\n\n"))
        .collect();
    let prompt = format!(
        "{INLINE_PREAMBLE}\n\n{}\n\n{}\n\n{finals}",
        read(&prompts_path("edition-front-matter.md"))?,
        section("titles and back covers already printed", &printed)
    );
    let names = front_matter_names(&edition);
    let drafted = caller.call_with_parse("front-matter", model, &prompt, |reply| {
        parse_front_matter(reply, &names, &past)
    })?;
    let filled = fill_todos(&read(edition_yaml)?, &drafted);
    parse_yaml::<EditionFile>(&filled)
        .with_context(|| format!("{} no longer parses after drafting", edition_yaml.display()))?;
    write_atomic(edition_yaml, filled)?;
    Ok(true)
}

fn parse_labels(
    reply: &str,
    todo: &[(String, String)],
) -> Result<HashMap<String, (String, String)>> {
    let rows: HashMap<&str, (&str, &str)> = reply
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('|').map(str::trim);
            Some((parts.next()?, (parts.next()?, parts.next()?)))
        })
        .collect();
    todo.iter()
        .map(|(id, title)| {
            let &(short, emphasis) = rows
                .get(id.as_str())
                .ok_or_else(|| anyhow!("labels reply has no line for {id}"))?;
            let inside = |part: &str| !part.is_empty() && title.contains(part) && !part.contains('\u{2014}');
            if !(inside(short) && inside(emphasis)) || short.chars().count() > 40 {
                bail!(
                    "labels for {id}: short_title {short:?} (40 characters at most) and display_emphasis \
                     {emphasis:?} must each be copied exactly from the title {title:?}"
                );
            }
            Ok((id.clone(), (short.to_string(), emphasis.to_string())))
        })
        .collect()
}

fn patch_labels(text: &str, labels: &HashMap<String, (String, String)>) -> String {
    let mut current: Option<&(String, String)> = None;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            if let Some(id) = line.strip_prefix("- id: ") {
                let id = serde_norway::from_str::<String>(id).unwrap_or(id.to_string());
                current = labels.get(&id);
            }
            match current {
                Some((short, _)) if line.starts_with("  short_title: ") => {
                    format!("  short_title: {}", yq(short))
                }
                Some((_, emphasis)) if line == "  display_emphasis: TODO" => {
                    format!("  display_emphasis: {}", yq(emphasis))
                }
                _ => line.to_string(),
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

fn article_labels(caller: &Caller, model: &ModelSpec, edition_yaml: &Path) -> Result<bool> {
    let text = read(edition_yaml)?;
    let edition: EditionFile = parse_yaml(&text)?;
    let todo: Vec<(String, String)> = edition
        .articles
        .iter()
        .filter(|a| a.display_emphasis.as_deref() == Some("TODO"))
        .map(|a| (a.id.clone(), a.title.clone()))
        .collect();
    if todo.is_empty() {
        return Ok(false);
    }
    let list: String = todo
        .iter()
        .map(|(id, title)| format!("{id}: {title}\n"))
        .collect();
    let prompt = format!(
        "{INLINE_PREAMBLE}\n\n{}\n\n{}",
        read(&prompts_path("article-labels.md"))?,
        section("articles", &list)
    );
    let labels = caller.call_with_parse("article-labels", model, &prompt, |reply| {
        parse_labels(reply, &todo)
    })?;
    let patched = patch_labels(&text, &labels);
    parse_yaml::<EditionFile>(&patched)
        .with_context(|| format!("{} no longer parses after labeling", edition_yaml.display()))?;
    write_atomic(edition_yaml, patched)?;
    Ok(true)
}

const GENERIC_CAPS: [&str; 18] = [
    "AI", "ML", "API", "APIs", "CEO", "CTO", "CFO", "COO", "CPO", "CISO", "VP", "PhD", "SRE",
    "LLM", "LLMs", "US", "UK", "I",
];

static DESCRIBED_ORG: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)\b(?:at|of|for|with|on|from|in|by)\s+((?:a|an|the)\s+(?:[\w'’-]+\s+){0,5}?(?:company|startup|firm|lab|organi[sz]ation|platform|provider|network|blog|website|site|newsletter|publication|consultancy|agency))\b",
    )
    .unwrap()
});

static GENERIC_BIO: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"(?i)\b(?:personal (?:blog|website|site|page|newsletter)|social media|professional network)",
    )
    .unwrap()
});

fn is_proper(token: &str, first: bool) -> bool {
    let t = token.trim_matches(|c: char| !c.is_alphanumeric());
    let marked = t.chars().skip(1).any(|c| c.is_uppercase() || c == '.')
        || (t.chars().any(char::is_alphabetic) && t.chars().any(|c| c.is_ascii_digit()));
    !GENERIC_CAPS.contains(&t.trim_end_matches("'s").trim_end_matches("’s"))
        && (marked || (!first && t.starts_with(char::is_uppercase)))
}

fn names_something(text: &str, at_start: bool) -> bool {
    text.split_whitespace()
        .enumerate()
        .any(|(i, w)| is_proper(w, at_start && i == 0))
}

fn several_authors(byline: &str) -> bool {
    byline
        .split([',', '&'])
        .flat_map(|p| p.split(" and "))
        .filter(|p| !p.trim().is_empty())
        .count()
        > 1
}

fn bio_misses(bio: &str, author: &str, title: &str) -> Vec<String> {
    let words = |text: &str, min: usize| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() >= min && *w != "and")
            .map(str::to_lowercase)
            .collect()
    };
    let lower: Vec<String> = bio
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.starts_with(char::is_uppercase))
        .map(str::to_lowercase)
        .collect();
    let named = words(bio, 1);
    let mut misses: Vec<String> = words(author, 3)
        .into_iter()
        .filter(|w| named.contains(w))
        .chain(words(title, 5).into_iter().filter(|w| lower.contains(w)))
        .map(|w| format!("drop {w:?}: the bio never repeats the byline or describes the article"))
        .collect();
    if bio.is_empty()
        || bio.chars().count() > 100
        || !bio.ends_with('.')
        || bio.contains('\u{2014}')
    {
        misses.push(format!(
            "{bio:?} must be one sentence of at most 100 characters ending with a period"
        ));
    }
    let unnamed = |text: &str| {
        format!("{text:?} names no organization, project, or publication: name the author's employer, company, project, or blog by its own name, as in \"Engineers at Uber.\"")
    };
    if !names_something(bio, true) {
        misses.push(unnamed(bio));
    } else if several_authors(author) {
        misses.extend(
            bio.split([',', ';'])
                .enumerate()
                .filter(|(i, part)| !names_something(part, *i == 0))
                .map(|(_, part)| unnamed(part.trim())),
        );
    }
    misses.extend(
        DESCRIBED_ORG
            .captures_iter(bio)
            .map(|c| c[1].to_string())
            .filter(|phrase| !names_something(phrase, false))
            .chain(GENERIC_BIO.find_iter(bio).map(|m| m.as_str().to_string()))
            .map(|phrase| {
                format!("{phrase:?} describes instead of naming: say which one, by its own name")
            }),
    );
    misses
}

fn parse_bio(reply: &str, author: &str, title: &str) -> Result<String> {
    let bio = reply
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or("");
    let misses = bio_misses(bio, author, title);
    match misses.is_empty() {
        true => Ok(bio.to_string()),
        false => Err(anyhow!("bio: {}", misses.join("; "))),
    }
}

fn bio_sources(sids: &[String]) -> String {
    let excerpt = |text: &str| {
        let words: Vec<&str> = text.split_whitespace().collect();
        match words.len() > 400 {
            true => format!(
                "{} [...] {}",
                words[..200].join(" "),
                words[words.len() - 200..].join(" ")
            ),
            false => words.join(" "),
        }
    };
    sids.iter()
        .map(|sid| {
            let dir = Path::new("library/sources").join(sid);
            let record =
                parse_yaml::<SourceRecord>(&read(&dir.join("record.yaml")).unwrap_or_default())
                    .unwrap_or_default();
            format!(
                "author: {}\nsite: {}\nurl: {}\ntitle: {}\n\n{}\n",
                record.author.unwrap_or_default(),
                record.site.unwrap_or_default(),
                record.url,
                record.title,
                excerpt(&read(&dir.join("article.md")).unwrap_or_default())
            )
        })
        .collect::<Vec<_>>()
        .join("\n---\n\n")
}

fn patch_bios(text: &str, bios: &HashMap<String, String>) -> String {
    let mut current: Option<&String> = None;
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            if let Some(id) = line.strip_prefix("- id: ") {
                let id = serde_norway::from_str::<String>(id).unwrap_or(id.to_string());
                current = bios.get(&id);
            }
            match current {
                Some(bio) if line.starts_with("  author_note: ") => {
                    format!("  author_note: {}", yq(bio))
                }
                _ => line.to_string(),
            }
        })
        .collect();
    lines.join("\n") + "\n"
}

fn author_bios(
    caller: &Caller,
    model: &ModelSpec,
    edition_yaml: &Path,
    redraft: bool,
) -> Result<(usize, usize)> {
    let text = read(edition_yaml)?;
    let edition: EditionFile = parse_yaml(&text)?;
    let todo: Vec<_> = edition
        .articles
        .iter()
        .filter(|a| match a.author_note.as_deref() {
            Some("TODO") => true,
            Some(note) => redraft && !note.is_empty(),
            None => false,
        })
        .collect();
    let template = read(&prompts_path("author-bios.md"))?;
    let mut spec = model.clone();
    spec.web = true;
    let results = parallel(&todo, |a| {
        let prompt = template.replace("{byline}", &a.author)
            + &section("sources", &bio_sources(&a.source_ids));
        caller.call_with_parse(&format!("author-bio-{}", a.id), &spec, &prompt, |reply| {
            parse_bio(reply, &a.author, &a.title)
        })
    });
    let mut bios = HashMap::new();
    for (a, result) in todo.iter().zip(results) {
        match result {
            Ok(bio) => drop(bios.insert(a.id.clone(), bio)),
            Err(e) => println!("  author bio for {} failed, left as it was: {e:#}", a.id),
        }
    }
    let patched = patch_bios(&text, &bios);
    parse_yaml::<EditionFile>(&patched)
        .with_context(|| format!("{} no longer parses after the bios", edition_yaml.display()))?;
    write_atomic(edition_yaml, patched)?;
    Ok((bios.len(), todo.len() - bios.len()))
}

fn fill_todos(text: &str, drafted: &HashMap<String, String>) -> String {
    let filled: Vec<String> = text
        .lines()
        .map(|line| match front_todo(line) {
            Some((todo, "title")) if !todo.starts_with(' ') => format!(
                "{TITLE_WHY}{}\n{TITLE_OPTIONS}\n{}title: {}",
                drafted["title_why"].trim(),
                drafted["title_options"]
                    .split(" | ")
                    .map(|o| format!("{TITLE_OPTION}{}\n", o.trim()))
                    .collect::<String>(),
                yq(&drafted["title"])
            ),
            Some((todo, key)) => format!("{}{}", &todo[..todo.len() - 4], yq(&drafted[*key])),
            None => line.to_string(),
        })
        .collect();
    filled.join("\n") + "\n"
}

fn print_next_steps(
    caller: &Caller,
    model: &ModelSpec,
    edition_dir: &Path,
    edition_id: &str,
    plan: &Plan,
    run_dir: &Path,
) -> Result<()> {
    let edition_yaml = edition_dir.join("edition.yaml");
    println!(
        "\n{}",
        scaffold_edition_yaml(edition_dir, edition_id, plan)?
    );
    for added in sync_cards(&edition_yaml, edition_id, run_dir)? {
        println!("added card rows for {added} to {}", edition_yaml.display());
    }
    if article_labels(caller, model, &edition_yaml)? {
        println!("drafted short titles and display emphasis (review them)");
    }
    if author_bios(caller, model, &edition_yaml, false)?.0 > 0 {
        println!("drafted author bios (review them)");
    }
    let edition: EditionFile = parse_yaml(&read(&edition_yaml)?)?;
    let dropped = crate::anchors::reanchor(
        &edition,
        &edition_yaml,
        run_dir,
        &ModelSpec::parse("haiku")?,
    )?;
    for figure in &dropped {
        println!("  no heading fits figure {figure}: set its anchor or delete the row");
    }
    if front_matter(caller, model, &edition_yaml, run_dir)? {
        println!(
            "drafted title, deck, and back cover into {} (review them)",
            edition_yaml.display()
        );
    }
    println!(
        "\nnext:\n  1. read the finals under {}/articles/*/final.md\n  \
         2. edit {}: review the drafted title and cover copy; article order, figures\n  \
         3. mag art {edition_id}            (image candidates; pick in art/showcase.html)\n  \
         4. mag source-codes {edition_id}   (after picking opener art)\n  \
         5. mag render {edition_id}",
        run_dir.display(),
        edition_yaml.display()
    );
    if plan
        .articles
        .iter()
        .any(|a| content_mode(a).is_ok_and(|m| m == ContentMode::ModelCard))
    {
        println!("  and for the model cards: mag art {edition_id} --only card   (pick in art/showcase.html, then --promote)");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_mode_rewrites_the_row_and_drops_what_the_new_mode_does_not_print() {
        let text = "title: T\narticles:\n- id: a\n  content_mode: article\n  opener_art:\n    path: x.jpg\n  figures:\n  - id: figure-1\n    path: f.png\n  tail_art_path: t.jpg\n- id: b\n  content_mode: article\n  figures:\n  - id: figure-1\nclosing_plates: []\n";
        let modes = [
            ("a".to_string(), "brief".to_string()),
            ("b".to_string(), "key_ideas".to_string()),
        ];
        let (out, changed) = resync_modes(text, &modes);
        assert_eq!(changed.len(), 2);
        assert_eq!(
            out,
            "title: T\narticles:\n- id: a\n  content_mode: brief\n- id: b\n  content_mode: key_ideas\nclosing_plates: []\n"
        );
        let (_, none) = resync_modes(&out, &modes);
        assert!(none.is_empty());
    }

    #[test]
    fn a_model_card_row_scaffolds_its_card_and_card_art() {
        let row: serde_norway::Value = serde_norway::from_str(
            "id: astra\ntitle: Astra\nauthor: OpenAI\ncontent_mode: model_card\nsource_ids: [a-1]\n",
        )
        .unwrap();
        let yaml = article_scaffold(&row, "023").unwrap();
        assert!(
            yaml.contains(
                "  cards:\n  - path: editions/023/articles/astra.card.json\n    art_path: TODO\n"
            ) && !yaml.contains("opener_art")
                && yaml.contains("author_note: ''")
        );
        assert_eq!(
            writer_prompt_file(ContentMode::ModelCard).unwrap(),
            "article.md"
        );
    }

    #[test]
    fn yq_round_trips_every_awkward_scalar() {
        for raw in [
            "true", "null", "~", "1984", "- x", "? x", "a: b", "it's", "a\nb", "", "# x", "yes",
            "0x1F", "1e3", "@x", "a #b", "x:", "'q'", "\"q\"", "é: ü",
        ] {
            let doc: serde_norway::Value =
                serde_norway::from_str(&format!("k: {}\n", yq(raw))).unwrap();
            assert_eq!(doc["k"].as_str(), Some(raw), "{raw:?} -> {}", yq(raw));
        }
    }

    #[test]
    fn cleanup_cuts_only_head_or_tail_prose() {
        let body = "Lede\n\n```\na\n\nb\n```\n\nOne two three\n\nMiddle words here\n\nMore words\n\nFollow us";
        let b = blocks(body);
        assert_eq!(b.len(), 6);
        assert_eq!(b[1], "```\na\n\nb\n```");
        let mut long = vec!["word ".repeat(20); 10];
        long[9] = "Join our Discord".to_string();
        assert_eq!(
            parse_cuts("1 | dup\n10 | promo", &long).unwrap(),
            vec![1, 10]
        );
        assert!(parse_cuts("none", &long).unwrap().is_empty());
        assert!(parse_cuts("5 | mid", &long).is_err());
        assert!(parse_cuts("2 | code", &b).is_err());
        assert!(parse_cuts("1 | a\n2 | b\n3 | c", &long).is_err());
        assert!(parse_cuts("sure", &long).is_err());
    }

    #[test]
    fn a_repunctuation_reply_must_keep_the_draft() {
        let draft = "word ".repeat(100);
        assert!(keeps_words(draft.clone(), 90).is_ok());
        assert!(keeps_words("My previous answer was cut off.".to_string(), 90).is_err());
    }

    #[test]
    fn verbatim_body_drops_every_heading_that_repeats_the_title() {
        let src = "# The Rise\n\nBy A\n\nIntro.\n\n## The rise\n\nBody.\n\n## Other\n";
        let body = verbatim_body(&[("s".to_string(), src.to_string())]).unwrap();
        assert_eq!(body, "Intro.\n\n\nBody.\n\n## Other\n");
        let opens_on_heading = "# T\n\n## Section\n\nFirst.\n";
        let body = verbatim_body(&[("s".to_string(), opens_on_heading.to_string())]).unwrap();
        assert_eq!(body, "First.\n");
        let preface = "# A guide\n\n# for you\n\n# Objective\n\nGo.\n";
        let body = verbatim_body(&[("s".to_string(), preface.to_string())]).unwrap();
        assert_eq!(body, "A guide\\\nfor you\n\n# Objective\n\nGo.\n");
    }

    #[test]
    fn a_bio_never_repeats_the_byline_or_the_title_and_is_patched_into_its_row() {
        let title = "Notes on the Analytical Engine";
        assert!(parse_bio(
            "Mathematician at the Royal Society, 1815-1852.",
            "Ada Lovelace",
            title
        )
        .is_ok());
        assert!(parse_bio("Lovelace wrote these at Cambridge.", "Ada Lovelace", title).is_err());
        assert!(parse_bio(
            "Explains the analytical engine at Cambridge.",
            "Ada Lovelace",
            title
        )
        .is_err());
        assert!(parse_bio(
            "Engineers at Uber.",
            "A B",
            "How Uber Protects Against Retry Storms"
        )
        .is_ok());
        let bios = HashMap::from([("g".to_string(), "Engineer at Cloudflare.".to_string())]);
        assert_eq!(
            patch_bios(
                "- id: g\n  author_note: TODO\n- id: h\n  author_note: Old.\n",
                &bios
            ),
            "- id: g\n  author_note: Engineer at Cloudflare.\n- id: h\n  author_note: Old.\n"
        );
        assert_eq!(
            patch_bios("- id: g\n  author_note: Generic.\n", &bios),
            "- id: g\n  author_note: Engineer at Cloudflare.\n"
        );
    }

    #[test]
    fn a_bio_names_the_organization_instead_of_describing_it() {
        let rejected = [
            (
                "Engineers at a web infrastructure and security company.",
                "Celso Martinho, Gabriel Massadas",
            ),
            (
                "Engineers at the ride-hailing company.",
                "Deepanshu Mehndiratta, Alok Srivastava",
            ),
            (
                "Cofounder and CEO of a serverless streams startup.",
                "Shikhar Bhushan",
            ),
            (
                "Writes for a professional network's engineering blog.",
                "Krithika R.",
            ),
            (
                "Software engineer who writes on a personal blog.",
                "Riccardo Busetti",
            ),
            ("Writes essays on a personal website.", "Ryan Greene"),
            (
                "Engineers who write about databases and distributed systems.",
                "Phil Eaton, Shikhar Bhushan",
            ),
            ("Developer educator and author.", "Nader Dabit"),
            ("AI safety and research company.", "Anthropic"),
            (
                "Formal methods writer, AWS engineer, and distributed systems researcher.",
                "Hillel Wayne, Marc Brooker, Heidi Howard",
            ),
            ("Google engineer at a search company.", "Goran Petrovic"),
        ];
        for (bio, byline) in rejected {
            assert!(!bio_misses(bio, byline, "A title").is_empty(), "{bio}");
        }
        let accepted = [
            (
                "Engineers at Uber.",
                "Deepanshu Mehndiratta, Alok Srivastava",
            ),
            (
                "Cofounder and CEO of S2, the serverless streams API.",
                "Shikhar Bhushan",
            ),
            ("Writes for the LinkedIn engineering blog.", "Krithika R."),
            (
                "CTO at Imprint and writes the Irrational Exuberance blog.",
                "Will Larson",
            ),
            (
                "seL4 lead at UNSW, CompCert creator, and the creator of Dafny.",
                "Gernot Heiser, Xavier Leroy, K. Rustan M. Leino",
            ),
            (
                "Creators of KLEE, at Imperial College London and Stanford.",
                "Cristian Cadar, Daniel Dunbar, Dawson Engler",
            ),
            ("Makers of Claude.", "Anthropic"),
            (
                "Writes at riccardobusetti.me about compilers.",
                "Riccardo Busetti",
            ),
        ];
        for (bio, byline) in accepted {
            assert_eq!(
                bio_misses(bio, byline, "A title"),
                Vec::<String>::new(),
                "{bio}"
            );
        }
    }

    #[test]
    fn labels_are_copied_from_the_title_and_patched_into_their_row() {
        let todo = vec![("g".to_string(), "Genie 4: A new world".to_string())];
        let labels = parse_labels("g | Genie 4 | Genie\n", &todo).unwrap();
        assert!(parse_labels("g | Genie Five | Genie\n", &todo).is_err());
        assert!(parse_labels("other | Genie 4 | Genie\n", &todo).is_err());
        let yaml = "- id: g\n  title: x\n  short_title: long\n  display_emphasis: TODO\n- id: h\n  short_title: keep\n";
        assert_eq!(
            patch_labels(yaml, &labels),
            "- id: g\n  title: x\n  short_title: Genie 4\n  display_emphasis: Genie\n- id: h\n  short_title: keep\n"
        );
    }

    #[test]
    fn fill_todos_leaves_edited_lines_alone() {
        let drafted = HashMap::from([
            ("title".to_string(), "Drafted".to_string()),
            ("subtitle".to_string(), "Sub".to_string()),
        ]);
        let out = fill_todos("title: Edited by hand\nsubtitle: TODO\n", &drafted);
        assert_eq!(out, "title: Edited by hand\nsubtitle: Sub\n");
    }

    #[test]
    fn a_new_plan_article_is_appended_before_the_trailing_keys() {
        let dir = std::env::temp_dir().join(format!("mag-append-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("edition.yaml");
        fs::write(
            &path,
            "id: '099'\narticles:\n- id: old\n  title: Edited\ntail_art_fit: contain\n",
        )
        .unwrap();
        let plan: Plan = serde_norway::from_str(
            "edition: {id: '099'}\narticles:\n- {id: old, title: Old, source_ids: []}\n- {id: new, title: New, content_mode: verbatim, source_ids: []}\n",
        )
        .unwrap();
        let msg = append_missing_articles(&path, "099", &plan).unwrap();
        let out = read(&path).unwrap();
        assert!(msg.contains("added new"), "{msg}");
        let spec: serde_norway::Value = serde_norway::from_str(&out).unwrap();
        let ids: Vec<&str> = spec["articles"]
            .as_sequence()
            .unwrap()
            .iter()
            .map(|a| a["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["old", "new"]);
        assert_eq!(spec["articles"][0]["title"].as_str(), Some("Edited"));
        assert_eq!(spec["tail_art_fit"].as_str(), Some("contain"));
        assert!(append_missing_articles(&path, "099", &plan)
            .unwrap()
            .contains("already lists"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn source_range_slices_between_unique_markers() {
        let text = "# T\n\n## 1. Intro\nA\n\n## 2. Depth\nB\n\n## 3. End\nC\n".to_string();
        let range: serde_norway::Value =
            serde_norway::from_str("{begin: '## 2. Depth', end: '## 3. End'}").unwrap();
        assert_eq!(
            ranged(text.clone(), Some(&range)).unwrap(),
            "## 2. Depth\nB\n"
        );
        let open: serde_norway::Value = serde_norway::from_str("{begin: '## 3. End'}").unwrap();
        assert_eq!(ranged(text.clone(), Some(&open)).unwrap(), "## 3. End\nC\n");
        let ambiguous: serde_norway::Value = serde_norway::from_str("{begin: '## '}").unwrap();
        assert!(ranged(text.clone(), Some(&ambiguous)).is_err());
        let backwards: serde_norway::Value =
            serde_norway::from_str("{begin: '## 3. End', end: '## 1. Intro'}").unwrap();
        assert!(ranged(text, Some(&backwards)).is_err());
    }

    #[test]
    fn em_dash_composed_prose_is_a_violation() {
        let sources = vec![("s".to_string(), "plain source text".to_string())];
        let body = "A claim \u{2014} and its clincher.";
        assert_eq!(em_dash_violations(body, &sources).len(), 1);
    }

    #[test]
    fn em_dash_inside_verbatim_source_run_passes() {
        let quoted = "the walls \u{2014} not the mind \u{2014} were the problem";
        let sources = vec![("s".to_string(), format!("He wrote that {quoted}, twice."))];
        let body = format!("As the author put it, \"{quoted}\".");

        assert!(em_dash_violations(&body, &sources).is_empty());
    }

    #[test]
    fn em_dash_inside_code_fence_is_ignored() {
        let sources = vec![("s".to_string(), String::new())];
        let body = "```\nlet x = \"\u{2014}\";\n```\nProse without dashes.";
        assert!(em_dash_violations(body, &sources).is_empty());
    }

    #[test]
    fn em_dash_violation_reports_the_line() {
        let sources: Vec<(String, String)> = vec![];
        let body = "Fine line.\nBad \u{2014} line.\nFine again.";
        let v = em_dash_violations(body, &sources);
        assert_eq!(v, vec!["Bad \u{2014} line.".to_string()]);
    }

    fn test_prompt(article: &serde_norway::Value, sources: &[(String, String)]) -> String {
        let file = writer_prompt_file(content_mode(article).unwrap()).unwrap();
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../prompts")
            .join(file);
        fill_prompt(&read(&path).unwrap(), file, article, sources, None, &[]).unwrap()
    }

    fn article_row() -> serde_norway::Value {
        serde_norway::from_str(
            "id: mcp\ntitle: MCP in a Nutshell\ncontent_mode: in_a_nutshell\nsource_ids: [a-1, b-2]\n",
        )
        .unwrap()
    }

    #[test]
    fn writer_prompt_opens_with_sources_block() {
        let sources = vec![("a-1".to_string(), "SOURCE TEXT".to_string())];
        let row: serde_norway::Value =
            serde_norway::from_str("content_mode: article\ntitle: T\n").unwrap();
        let p = test_prompt(&row, &sources);
        assert!(p.starts_with("<sources>\n\nSOURCE TEXT\n\n</sources>\n\n"));
        assert!(p.contains("90% orwell"));
    }

    #[test]
    fn nutshell_prompt_substitutes_topic() {
        let sources = vec![("a-1".to_string(), "S".to_string())];
        let p = test_prompt(&article_row(), &sources);
        assert!(p.contains("MCP in a Nutshell, covered in <sources>."));
        assert!(!p.contains("{topic}"));
    }

    #[test]
    fn article_frontmatter_is_deterministic() {
        let fm = article_frontmatter(&article_row()).unwrap();
        assert_eq!(
            fm,
            "---\nsource_ids:\n- a-1\n- b-2\ncontent_mode: in_a_nutshell\nlabel: IN A NUTSHELL\n---\n\n"
        );
    }

    #[test]
    fn source_images_carry_the_heading_above_them() {
        let text = "# T\n\n![lead](media/000.png)\n\n## One\n\n![a](media/001.png)\n\n### Two\n\n![](media/002.png)\n![web](https://x/y.png)\n";
        let images: Vec<(String, String, String)> = images_in(text)
            .into_iter()
            .map(|i| (i.media, i.alt, i.anchor))
            .collect();
        let row = |m: &str, a: &str, h: &str| (m.to_string(), a.to_string(), h.to_string());
        assert_eq!(
            images,
            vec![
                row("media/000.png", "lead", "__opener__"),
                row("media/001.png", "a", "One"),
                row("media/002.png", "", "Two"),
            ]
        );
    }

    #[test]
    fn every_title_comes_with_its_explainer() {
        let reply = |options: &str| {
            format!("title: T\nsubtitle: S\nback_text: Count the spoons.\ntitle_options: {options}\ntitle_why: W holds all.\n")
        };
        assert!(parse_front_matter(&reply("A (a) | B"), &[], &[]).is_err());
        let drafted = parse_front_matter(&reply("A (pictures a) | B (holds b)"), &[], &[]).unwrap();
        let filled = fill_todos("title: TODO\n", &drafted);
        assert_eq!(
            filled,
            "# why this title: W holds all.\n# other title directions:\n#   - A (pictures a)\n#   - B (holds b)\ntitle: T\n"
        );
    }

    #[test]
    fn the_back_cover_names_no_article_title_or_author() {
        let names = [
            "Introducing PACT".to_string(),
            "PACT".to_string(),
            "Mitchell Hashimoto".to_string(),
        ];
        let reply = |back: &str| {
            format!("title: T\nsubtitle: S\nback_text: {back}\ntitle_options: A (a) | B (b)\ntitle_why: W\n")
        };
        assert!(parse_front_matter(
            &reply("Your agent has more keys than you do. Count them."),
            &names,
            &[]
        )
        .is_ok());
        assert!(parse_front_matter(&reply("Impact first, questions later."), &names, &[]).is_ok());
        for bad in [
            "Ask Mitchell Hashimoto why.",
            "PACT says no.",
            "Open this issue now.",
            "The articles disagree.",
        ] {
            assert!(
                parse_front_matter(&reply(bad), &names, &[]).is_err(),
                "{bad}"
            );
        }
        let long = ["word"; 41].join(" ");
        assert!(parse_front_matter(&reply(&long), &names, &[]).is_err());
    }

    #[test]
    fn the_back_cover_and_title_never_echo_earlier_editions() {
        let past = [(
            "Inside Jobs".to_string(),
            "Ten thousand new coworkers. None of them sleep, all of them have your keys."
                .to_string(),
        )];
        let reply = |title: &str, back: &str| {
            format!("title: {title}\nsubtitle: S\nback_text: {back}\ntitle_options: A (a) | B (b)\ntitle_why: W\n")
        };
        assert!(parse_front_matter(
            &reply("Hard Hats", "Your new coworker works all night."),
            &[],
            &past
        )
        .is_err());
        assert!(
            parse_front_matter(&reply("inside jobs", "Count the spoons."), &[], &past).is_err()
        );
        assert!(
            parse_front_matter(&reply("Hard Hats", "Count the spoons twice."), &[], &past).is_ok()
        );
    }

    #[test]
    fn verbatim_body_strips_capture_chrome_only() {
        let src = "# Title\n\nBy: A. Author - 2026\n\nFirst para.\n\n![fig](media/001.png)\n\n## Head\n\nSecond - para.\n\n1. Step.\n\n   ![nested](media/002.png)\n";
        let body = verbatim_body(&[("s-1".to_string(), src.to_string())]).unwrap();
        assert_eq!(
            body,
            "First para.\n\n\n## Head\n\nSecond - para.\n\n1. Step.\n"
        );
        assert!(verbatim_body(&[]).is_err());
        let dotted = "# Title\n\nBy Ann Lee & Bo Chen \u{b7} Sep 23, 2026\n\nBy design, first.\n";
        let body = verbatim_body(&[("s-1".to_string(), dotted.to_string())]).unwrap();
        assert_eq!(body, "By design, first.\n");
        for byline in [
            "Cognition \u{b7} October 5, 2026",
            "OpenAI",
            "Jane Doe \u{b7} Example Blog \u{b7} March 4, 2021",
        ] {
            let src = format!("# Title\n\n{byline}\n\nToday we ship.\n");
            let body = verbatim_body(&[("s-1".to_string(), src)]).unwrap();
            assert_eq!(body, "Today we ship.\n", "{byline}");
        }
        let repeated = "# Title\n\nOpenAI\n\n## Title\n\nThe page repeats its own title.\n";
        let body = verbatim_body(&[("s-1".to_string(), repeated.to_string())]).unwrap();
        assert_eq!(body, "The page repeats its own title.\n");
        let opening = "# Title\n\nOpenAI\n\n## Other\n\nThe opener needs a paragraph first.\n";
        let body = verbatim_body(&[("s-1".to_string(), opening.to_string())]).unwrap();
        assert_eq!(body, "The opener needs a paragraph first.\n");
        let linked = "# Title\n\nLast line.\n\n[https://a.com/p](https://a.com/p)\n\nhttps://a.com/p\n\n[See more](https://a.com/p)\n";
        let body = verbatim_body(&[("s-1".to_string(), linked.to_string())]).unwrap();
        assert_eq!(body, "Last line.\n\n\n[See more](https://a.com/p)\n");
        let unbylined = "# Title\n\nThe first paragraph opens with a sentence.\n";
        let body = verbatim_body(&[("s-1".to_string(), unbylined.to_string())]).unwrap();
        assert_eq!(body, "The first paragraph opens with a sentence.\n");
    }

    #[test]
    fn extract_body_drops_leading_headings_only() {
        let reply = "# MCP in a Nutshell\n\n## The 30-Second Version\n\nAn AI application needs things.\n\n## Later\n\nMore.";
        assert_eq!(
            extract_body(reply, "t").unwrap(),
            "An AI application needs things.\n\n## Later\n\nMore.\n"
        );
        assert_eq!(
            extract_body("Plain paragraph first.", "t").unwrap(),
            "Plain paragraph first.\n"
        );
        assert!(extract_body("# Only a title", "t").is_err());
        assert!(extract_body("   ", "t").is_err());
    }

    #[test]
    fn extract_body_promotes_bold_labels_to_headings() {
        let reply = "**Thirty seconds**\n\nIntro paragraph.\n\n**The curve**\n\nMore prose with **inline bold** kept.\n\n**A full sentence ends with a period.**\n\nTail.";
        assert_eq!(
            extract_body(reply, "t").unwrap(),
            "Intro paragraph.\n\n## The curve\n\nMore prose with **inline bold** kept.\n\n**A full sentence ends with a period.**\n\nTail.\n"
        );
    }

    #[test]
    fn strip_frontmatter_leaves_plain_text_alone() {
        assert_eq!(strip_frontmatter("no fm here"), "no fm here");
        assert_eq!(strip_frontmatter("---\na: b\n---\nbody"), "body");
    }

    #[test]
    fn editorial_notes_and_issue_articles_wire_into_prompt() {
        let row: serde_norway::Value = serde_norway::from_str(
            "id: pbt\ntitle: Property-based testing\nangle: Cover shrinking.\nnotes: Keep it concrete.\n",
        )
        .unwrap();
        let sources = vec![("s-1".to_string(), "Source body.".to_string())];
        let issue = vec![(
            2,
            "Unit tests".to_string(),
            "Body of article 2.".to_string(),
        )];
        let prompt = fill_prompt(
            "Write {topic}.",
            "guide.md",
            &row,
            &sources,
            Some("Special issue on verification."),
            &issue,
        )
        .unwrap();
        assert!(prompt.contains("<sources>\n\nSource body.\n\n</sources>"));
        assert!(prompt.contains(
            "<issue_articles>\n\n# 2. Unit tests\n\nBody of article 2.\n\n</issue_articles>"
        ));
        assert!(prompt.contains("<editorial_notes>\nIssue notes:\nSpecial issue on verification.\n\nArticle angle:\nCover shrinking.\n\nArticle notes:\nKeep it concrete.\n</editorial_notes>"));
        assert!(prompt.ends_with("Write Property-based testing.\n"));

        let plain: serde_norway::Value = serde_norway::from_str("id: a\ntitle: Plain\n").unwrap();
        let unchanged =
            fill_prompt("Write {topic}.", "article.md", &plain, &sources, None, &[]).unwrap();
        assert!(!unchanged.contains("<editorial_notes>"));
        assert!(!unchanged.contains("<issue_articles>"));
    }

    #[test]
    fn invented_code_blocks_allowed_for_synthetic_modes_only() {
        let sources = vec![("s-1".to_string(), "Some prose without code.".to_string())];
        let body = "Intro.\n\n```tla\nInit == x = 0\n```\n";
        assert!(validate_manuscript_rules(body, &sources, ContentMode::Article, "a").is_err());
        assert_eq!(
            validate_manuscript_rules(body, &sources, ContentMode::Guide, "g").unwrap(),
            (1, 1)
        );
        assert_eq!(
            validate_manuscript_rules(body, &sources, ContentMode::Map, "m").unwrap(),
            (1, 1)
        );
        assert!(validate_manuscript_rules("Bad[^1].", &sources, ContentMode::Guide, "g").is_err());
        assert!(validate_manuscript_rules("One.\n", &sources, ContentMode::Brief, "b").is_ok());
        assert!(
            validate_manuscript_rules("One.\n\nTwo.\n", &sources, ContentMode::Brief, "b").is_err()
        );
    }

    #[test]
    fn guide_and_map_prompt_files_and_empty_map_sources() {
        assert_eq!(writer_prompt_file(ContentMode::Guide).unwrap(), "guide.md");
        assert!(max_words(ContentMode::Guide) > max_words(ContentMode::Article));
        assert_eq!(max_words(ContentMode::Map), max_words(ContentMode::Guide));
        assert_eq!(writer_prompt_file(ContentMode::Map).unwrap(), "map.md");
        let row: serde_norway::Value =
            serde_norway::from_str("id: map\ntitle: Map\ncontent_mode: map\n").unwrap();
        assert!(article_sources("map", &row).unwrap().is_empty());
    }
}
