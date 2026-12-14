use crate::caller::{Caller, ModelSpec};
use crate::modelcard::squash;
use crate::util::{prompts_path, read};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use serde_norway::Value;
use std::path::Path;

pub const KINDS: [(&str, &str); 4] = [
    ("technique", "article"),
    ("model_launch", "model_card"),
    ("think_piece", "key_ideas"),
    ("news", "brief"),
];

#[derive(clap::Args)]
pub struct ClassifyArgs {
    #[arg(help = "Edition whose plan.yaml rows are classified")]
    pub edition: String,
    #[arg(
        long,
        help = "Write each row's content_mode from its kind (technique: article, model_launch: model_card, think_piece: key_ideas, news: brief)"
    )]
    pub apply: bool,
}

#[derive(Deserialize)]
struct Verdict {
    kind: String,
    evidence: String,
}

pub fn parse_kind(reply: &str, article: &str) -> Result<String> {
    let body = reply
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let verdict: Verdict = serde_json::Deserializer::from_str(body)
        .into_iter()
        .next()
        .context("the reply holds no JSON object")??;
    ensure!(
        KINDS.iter().any(|(k, _)| *k == verdict.kind),
        "kind {:?} is not one of technique, model_launch, think_piece, news",
        verdict.kind
    );
    ensure!(
        verdict.evidence.split_whitespace().count() >= 3,
        "the evidence {:?} is too short; copy a full sentence from the page",
        verdict.evidence
    );
    ensure!(
        squash(article).contains(&squash(&verdict.evidence)),
        "the evidence {:?} is not on the page; copy it character for character",
        verdict.evidence
    );
    Ok(verdict.kind)
}

pub fn detect_kind(caller: &Caller, label: &str, article: &str) -> Result<String> {
    let prompt = format!("{}\n{article}", read(&prompts_path("kind-detect.md"))?);
    let judge = |model: &str| -> Result<String> {
        caller.call_with_parse(label, &ModelSpec::parse(model)?, &prompt, |reply| {
            parse_kind(reply, article)
        })
    };
    judge("fable").or_else(|e| {
        println!("  {label}: fable failed ({e:#}); asking opus");
        judge("opus")
    })
}

pub fn mode_of(kind: &str) -> &'static str {
    KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("article", |(_, mode)| mode)
}

pub fn apply(row: &mut Value, kind: &str) {
    let now = row["content_mode"].as_str().unwrap_or("article");
    if now != "verbatim" && now != "map" {
        row["content_mode"] = mode_of(kind).into();
    }
    row["kind"] = kind.into();
}

pub fn run(args: &ClassifyArgs) -> Result<i32> {
    let path = Path::new("editions").join(&args.edition).join("plan.yaml");
    let mut plan: Value = serde_norway::from_str(&read(&path)?)?;
    let log_dir = Path::new(".magazine/classify");
    std::fs::create_dir_all(log_dir)?;
    let caller = Caller::new(log_dir);
    let snapshot: Vec<Value> = plan["articles"]
        .as_sequence()
        .context("plan.yaml has no articles list")?
        .clone();
    let found: Vec<Result<Option<String>>> = crate::util::parallel(&snapshot, |row| {
        let Some(source) = row["source_ids"][0].as_str() else {
            return Ok(None);
        };
        let article = read(&Path::new("library/sources").join(source).join("article.md"))?;
        detect_kind(&caller, &format!("kind {source}"), &article).map(Some)
    });
    let rows = plan["articles"].as_sequence_mut().context("no articles")?;
    for (row, result) in rows.iter_mut().zip(found) {
        let Some(kind) = result? else { continue };
        let id: String = row["id"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take(50)
            .collect();
        let now = row["content_mode"]
            .as_str()
            .unwrap_or("article")
            .to_string();
        if args.apply {
            apply(row, &kind);
        } else {
            row["kind"] = kind.clone().into();
        }
        let after = row["content_mode"].as_str().unwrap_or("article");
        println!("{id:<50} {kind:<13} {now} -> {after}");
    }
    crate::caller::write_atomic(&path, serde_norway::to_string(&plan)?)?;
    println!(
        "next: {}",
        if args.apply {
            format!("mag produce {}", path.display())
        } else {
            format!(
                "review the kinds, then mag classify {} --apply",
                args.edition
            )
        }
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_needs_evidence_on_the_page_and_sets_the_mode_unless_verbatim() {
        let page = "Delete the rules your old model needed. It saved 23%.";
        assert_eq!(
            parse_kind(
                r#"{"kind": "technique", "evidence": "Delete the rules your old model needed."}"#,
                page
            )
            .unwrap(),
            "technique"
        );
        assert!(parse_kind(
            r#"{"kind": "essay", "evidence": "Delete the rules your old model needed."}"#,
            page
        )
        .is_err());
        assert!(parse_kind(
            r#"{"kind": "news", "evidence": "Something not on the page at all."}"#,
            page
        )
        .is_err());
        let mut row: Value = serde_norway::from_str("content_mode: article").unwrap();
        apply(&mut row, "think_piece");
        assert_eq!(row["content_mode"].as_str(), Some("key_ideas"));
        let mut row: Value = serde_norway::from_str("content_mode: verbatim").unwrap();
        apply(&mut row, "news");
        assert_eq!(row["content_mode"].as_str(), Some("verbatim"));
    }
}
