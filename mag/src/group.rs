use crate::caller::{write_atomic, Caller, ModelSpec};
use crate::util::{prompts_path, read};
use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;
use serde_norway::{Mapping, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const MIN_PIECES: usize = 9;
const MAX_PIECES: usize = 18;

#[derive(clap::Args)]
pub struct GroupArgs {
    #[arg(
        required = true,
        help = "Editions whose plan.yaml rows are pooled and regrouped; issues fill these ids in order, then the next free ids"
    )]
    pub editions: Vec<String>,
    #[arg(long, default_value = "opus")]
    pub model: String,
}

#[derive(Deserialize)]
struct Issue {
    theme: String,
    articles: Vec<String>,
}

#[derive(Deserialize)]
struct Grouping {
    issues: Vec<Issue>,
}

fn plan_path(edition: &str) -> PathBuf {
    Path::new("editions").join(edition).join("plan.yaml")
}

fn row_id(row: &Value) -> String {
    row.get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn pooled_rows(editions: &[String]) -> Result<Vec<Value>> {
    let mut rows = Vec::new();
    for ed in editions {
        let plan: Value = serde_norway::from_str(&read(&plan_path(ed))?)
            .with_context(|| format!("parsing {}", plan_path(ed).display()))?;
        if let Some(list) = plan.get("articles").and_then(Value::as_sequence) {
            rows.extend(list.iter().cloned());
        }
    }
    Ok(rows)
}

fn describe(row: &Value) -> String {
    let get = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let sids: Vec<String> = row
        .get("source_ids")
        .and_then(Value::as_sequence)
        .map(|s| {
            s.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let dir = |sid: &String| Path::new("library/sources").join(sid);
    let words: usize = sids
        .iter()
        .filter_map(|s| read(&dir(s).join("article.md")).ok())
        .map(|t| t.split_whitespace().count())
        .sum();
    let synopses: Vec<String> = sids
        .iter()
        .filter_map(|s| read(&dir(s).join("record.yaml")).ok())
        .filter_map(|t| serde_norway::from_str::<Value>(&t).ok())
        .filter_map(|r| {
            r.get("synopsis")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect();
    format!(
        "- id: {}\n  title: {}\n  author: {}\n  mode: {}\n  source words: {words}\n  synopsis: {}\n",
        get("id"),
        get("title"),
        get("author"),
        get("content_mode"),
        synopses.join(" / ")
    )
}

pub fn issue_count(pieces: usize) -> usize {
    pieces.div_ceil(MAX_PIECES).max(1)
}

pub fn parse_grouping(
    reply: &str,
    ids: &[String],
    briefs: &HashSet<String>,
) -> Result<Vec<(String, Vec<String>)>> {
    let body = reply
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let g: Grouping =
        serde_json::from_str(body).context("the reply is not the JSON object asked for")?;
    let known: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let mut seen = HashSet::new();
    for id in g.issues.iter().flat_map(|i| &i.articles) {
        ensure!(
            known.contains(id.as_str()),
            "{id:?} is not one of the piece ids"
        );
        ensure!(
            seen.insert(id.as_str()),
            "{id:?} appears in more than one place"
        );
    }
    let missing: Vec<&str> = ids
        .iter()
        .map(String::as_str)
        .filter(|i| !seen.contains(i))
        .collect();
    ensure!(
        missing.is_empty(),
        "these pieces are in no issue: {}",
        missing.join(", ")
    );
    ensure!(
        g.issues.len() == issue_count(ids.len()),
        "{} issues; {} pieces make exactly {} (as few as fit {MAX_PIECES} pieces each)",
        g.issues.len(),
        ids.len(),
        issue_count(ids.len())
    );
    let features = |list: &[String]| list.iter().filter(|a| !briefs.contains(*a)).count();
    let floor = MIN_PIECES.min(features(ids));
    for i in &g.issues {
        ensure!(!i.theme.trim().is_empty(), "every issue needs a theme");
        ensure!(
            features(&i.articles) >= floor && i.articles.len() <= MAX_PIECES,
            "issue {:?} holds {} features and {} pieces in all; each needs at least {floor} features (briefs do not count) and at most {MAX_PIECES} pieces",
            i.theme,
            features(&i.articles),
            i.articles.len()
        );
    }
    Ok(g.issues
        .into_iter()
        .map(|i| (i.theme, i.articles))
        .collect())
}

fn target_ids(given: &[String], count: usize) -> Result<Vec<String>> {
    let mut out = given.to_vec();
    let mut next: u32 = given
        .iter()
        .filter_map(|e| e.parse().ok())
        .max()
        .context("edition ids must be numbers")?;
    while out.len() < count {
        next += 1;
        let id = format!("{next:03}");
        if !Path::new("editions").join(&id).exists() {
            out.push(id);
        }
    }
    Ok(out)
}

fn write_plan(edition: &str, theme: &str, rows: Vec<Value>) -> Result<()> {
    let mut head = Mapping::new();
    head.insert("id".into(), edition.into());
    head.insert("theme".into(), theme.into());
    let mut plan = Mapping::new();
    plan.insert("edition".into(), Value::Mapping(head));
    plan.insert("articles".into(), Value::Sequence(rows));
    let path = plan_path(edition);
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    write_atomic(&path, serde_norway::to_string(&Value::Mapping(plan))?)
}

pub fn run(args: &GroupArgs) -> Result<i32> {
    for ed in &args.editions {
        let yaml = Path::new("editions").join(ed).join("edition.yaml");
        if yaml.exists() {
            bail!(
                "{} exists: edition {ed} was already produced; move its edition.yaml and run dirs aside before regrouping",
                yaml.display()
            );
        }
    }
    let rows = pooled_rows(&args.editions)?;
    let ids: Vec<String> = rows.iter().map(row_id).collect();
    let briefs: HashSet<String> = rows
        .iter()
        .filter(|r| r.get("content_mode").and_then(Value::as_str) == Some("brief"))
        .map(row_id)
        .collect();
    ensure!(
        !ids.is_empty(),
        "no plan rows in {}",
        args.editions.join(", ")
    );
    let template = read(&prompts_path("group.md"))?
        .replace("{min}", &MIN_PIECES.to_string())
        .replace("{max}", &MAX_PIECES.to_string())
        .replace("{count}", &issue_count(ids.len()).to_string());
    let prompt = format!(
        "{template}\n{}",
        rows.iter().map(describe).collect::<String>()
    );
    let log_dir = Path::new(".magazine/group");
    std::fs::create_dir_all(log_dir)?;
    let caller = Caller::new(log_dir);
    let issues =
        caller.call_with_parse("group", &ModelSpec::parse(&args.model)?, &prompt, |r| {
            parse_grouping(r, &ids, &briefs)
        })?;
    let targets = target_ids(&args.editions, issues.len())?;
    for ((theme, members), ed) in issues.iter().zip(&targets) {
        let picked: Vec<Value> = members
            .iter()
            .filter_map(|m| rows.iter().find(|r| row_id(r) == *m).cloned())
            .collect();
        write_plan(ed, theme, picked)?;
        println!("{ed}: {theme} ({} pieces)", members.len());
        for m in members {
            println!("    {m}");
        }
    }
    for ed in targets.iter().skip(issues.len()) {
        write_plan(ed, "", Vec::new())?;
        println!("{ed}: left empty (fewer themes than editions)");
    }
    println!("next:");
    for ed in targets.iter().take(issues.len()) {
        println!("  mag produce editions/{ed}/plan.yaml");
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grouping_places_every_piece_once_in_issues_of_fair_size() {
        let ids: Vec<String> = (1..=MAX_PIECES + 1).map(|n| format!("p{n}")).collect();
        let none = HashSet::new();
        let json = |a: &[String], b: &[String]| {
            serde_json::json!({"issues": [{"theme": "A", "articles": a}, {"theme": "B", "articles": b}]}).to_string()
        };
        let (a, b) = ids.split_at(MIN_PIECES);
        assert_eq!(parse_grouping(&json(a, b), &ids, &none).unwrap().len(), 2);
        assert!(parse_grouping(&json(a, &b[1..]), &ids, &none).is_err());
        let dup: Vec<String> = [a[0].clone()]
            .into_iter()
            .chain(b[1..].iter().cloned())
            .collect();
        assert!(parse_grouping(&json(a, &dup), &ids, &none).is_err());
        let unknown: Vec<String> = b[1..].iter().cloned().chain(["zz".to_string()]).collect();
        assert!(parse_grouping(&json(a, &unknown), &ids, &none).is_err());
        let (small, big) = ids.split_at(MIN_PIECES - 1);
        assert!(parse_grouping(&json(small, big), &ids, &none).is_err());
        let one = serde_json::json!({"issues": [{"theme": "A", "articles": ids}]}).to_string();
        assert!(parse_grouping(&one, &ids, &none).is_err());
        let (x, rest) = ids.split_at(MIN_PIECES);
        let (y, z) = rest.split_at(1);
        let three = serde_json::json!({"issues": [{"theme": "A", "articles": x}, {"theme": "B", "articles": y}, {"theme": "C", "articles": z}]}).to_string();
        assert!(parse_grouping(&three, &ids, &none).is_err());
        let briefs: HashSet<String> = [a[0].clone()].into();
        assert!(parse_grouping(&json(a, b), &ids, &briefs).is_err());
    }
}
