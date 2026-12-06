use crate::modelcard::{Card, EvalScore};
use anyhow::{bail, Result};
use regex::Regex;
use serde::Deserialize;
use std::sync::LazyLock;

pub const LEADERBOARD_URL: &str = "https://artificialanalysis.ai/leaderboards/models";
const RSC_MARKER: &str = "self.__next_f.push([1,\"";
const ARRAY_MARKER: &str = "[{\"id\":\"";

static GENERAL_EVAL_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#""generalEvaluations":\[\{"name":"Artificial Analysis Intelligence Index (v\d+(?:\.\d+)*)""#,
    )
    .unwrap()
});

static INDEX_VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Artificial Analysis Intelligence Index (v\d+(?:\.\d+)*)").unwrap()
});

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub release_slug: String,
    pub release_name: String,
    pub suffix: Option<String>,
    pub deprecated: bool,
    pub intelligence_index: f64,
}

#[derive(Clone, Debug)]
pub struct Leaderboard {
    pub index: String,
    pub entries: Vec<Entry>,
    pub fetched: String,
}

#[derive(Deserialize)]
struct RawRelease {
    slug: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEntry {
    release: RawRelease,
    suffix: Option<String>,
    #[serde(default)]
    deprecated: bool,
    intelligence_index: Option<f64>,
}

pub fn today_utc() -> String {
    crate::caller::now_stamp()
        .split('T')
        .next()
        .unwrap_or_default()
        .to_string()
}

pub fn fetch_leaderboard() -> Result<Leaderboard> {
    let html = crate::capture::curl_text(LEADERBOARD_URL)?;
    parse_leaderboard(&html, &today_utc())
}

fn decode_rsc(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(pos) = rest.find(RSC_MARKER) {
        let start = pos + RSC_MARKER.len() - 1;
        let slice = &rest[start..];
        let mut de = serde_json::Deserializer::from_str(slice).into_iter::<String>();
        match de.next() {
            Some(Ok(chunk)) => {
                out.push_str(&chunk);
                rest = &slice[de.byte_offset()..];
            }
            _ => rest = &slice[1..],
        }
    }
    out
}

fn version_key(ver: &str) -> Vec<u32> {
    ver.trim_start_matches('v')
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

fn index_label(rsc: &str) -> String {
    if let Some(v) = GENERAL_EVAL_VERSION.captures(rsc).and_then(|c| c.get(1)) {
        return format!("AA Index {}", v.as_str());
    }
    INDEX_VERSION
        .captures_iter(rsc)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .max_by(|a, b| version_key(a).cmp(&version_key(b)))
        .map_or_else(|| "AA Index".to_string(), |v| format!("AA Index {v}"))
}

fn extract_entries(rsc: &str) -> Vec<Entry> {
    let mut best = Vec::new();
    let mut rest = rsc;
    while let Some(pos) = rest.find(ARRAY_MARKER) {
        let slice = &rest[pos..];
        if slice[..slice.len().min(200)].contains("\"release\":{\"slug\":") {
            let mut de = serde_json::Deserializer::from_str(slice).into_iter::<Vec<RawEntry>>();
            if let Some(Ok(raw)) = de.next() {
                let scored: Vec<Entry> = raw
                    .into_iter()
                    .filter_map(|e| {
                        Some(Entry {
                            release_slug: e.release.slug,
                            release_name: e.release.name,
                            suffix: e.suffix,
                            deprecated: e.deprecated,
                            intelligence_index: e.intelligence_index?,
                        })
                    })
                    .collect();
                if scored.len() > best.len() {
                    best = scored;
                }
            }
        }
        rest = &slice[ARRAY_MARKER.len()..];
    }
    best
}

pub fn parse_leaderboard(html: &str, fetched: &str) -> Result<Leaderboard> {
    let rsc = decode_rsc(html);
    let entries = extract_entries(&rsc);
    if entries.is_empty() {
        bail!("no Artificial Analysis Intelligence Index entries found on {LEADERBOARD_URL}");
    }
    Ok(Leaderboard {
        index: index_label(&rsc),
        entries,
        fetched: fetched.to_string(),
    })
}

pub fn slug_key(text: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else {
            dash = true;
        }
    }
    out
}

fn candidate_keys(card: &Card, slug_override: Option<&str>) -> Vec<String> {
    if let Some(explicit) = slug_override {
        return vec![slug_key(explicit)];
    }
    let mut keys = Vec::new();
    let mut push = |raw: &str| {
        let key = slug_key(raw);
        if !key.is_empty() && !keys.contains(&key) {
            keys.push(key);
        }
    };
    if let Some(existing) = &card.eval {
        push(&existing.slug);
    }
    if let Some(id) = &card.model_id {
        push(id.rsplit('/').next().unwrap_or(id));
    }
    push(&card.name);
    keys
}

fn clean_effort(suffix: Option<&str>) -> Option<String> {
    suffix
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

impl Leaderboard {
    pub fn lookup(&self, card: &Card, slug_override: Option<&str>) -> Option<EvalScore> {
        let keys = candidate_keys(card, slug_override);
        for key in &keys {
            let hits: Vec<&Entry> = self
                .entries
                .iter()
                .filter(|e| slug_key(&e.release_slug) == *key || slug_key(&e.release_name) == *key)
                .collect();
            if hits.is_empty() {
                continue;
            }
            let active: Vec<&Entry> = hits.iter().copied().filter(|e| !e.deprecated).collect();
            let pool = if active.is_empty() { hits } else { active };
            let best = pool
                .into_iter()
                .max_by(|a, b| a.intelligence_index.total_cmp(&b.intelligence_index))?;
            return Some(EvalScore {
                index: self.index.clone(),
                score: format!("{:.1}", best.intelligence_index),
                effort: clean_effort(best.suffix.as_deref()),
                slug: best.release_slug.clone(),
                fetched: self.fetched.clone(),
            });
        }
        None
    }
}

pub fn attach(card: &mut Card, board: Option<&Leaderboard>) -> Option<EvalScore> {
    let found = board?.lookup(card, None)?;
    card.eval = Some(found.clone());
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_html() -> String {
        let payload = r#"1:{"articles":[{"title":"Announcing the Artificial Analysis Intelligence Index v4.3"}],"generalEvaluations":[{"name":"Artificial Analysis Intelligence Index v5.0.2"}],"models":[{"id":"1","release":{"slug":"claude-fable-5-2","name":"Claude Fable 5.2"},"suffix":"Low, Default Fallback","deprecated":false,"intelligenceIndex":53.89},{"id":"2","release":{"slug":"claude-fable-5-2","name":"Claude Fable 5.2"},"suffix":"Max, Default Fallback","deprecated":false,"intelligenceIndex":64.765},{"id":"3","release":{"slug":"gpt-6-2-astra","name":"GPT-6.2 Astra"},"suffix":"Max","deprecated":false,"intelligenceIndex":62.189},{"id":"4","release":{"slug":"inkling-2-mini","name":"Inkling 2 Mini"},"suffix":null,"deprecated":false,"intelligenceIndex":20.131},{"id":"5","release":{"slug":"qwen4-35b-a3b","name":"Qwen4 35B A3B"},"suffix":"Xhigh","deprecated":false,"intelligenceIndex":24.714},{"id":"6","release":{"slug":"glm-5-4","name":"GLM-5.4"},"suffix":"Max","deprecated":false,"intelligenceIndex":41.681},{"id":"7","release":{"slug":"glm-5-4","name":"GLM-5.4"},"suffix":"Preview","deprecated":true,"intelligenceIndex":99.9},{"id":"8","release":{"slug":"unscored","name":"Unscored"},"suffix":null,"deprecated":false,"intelligenceIndex":null}]}"#;
        let encoded = serde_json::to_string(payload).unwrap();
        format!("<script>self.__next_f.push([1,{encoded}])</script>")
    }

    fn named_card(name: &str, model_id: Option<&str>) -> Card {
        Card {
            name: name.into(),
            model_id: model_id.map(str::to_string),
            ..Card::default()
        }
    }

    #[test]
    fn parses_rsc_chunks_version_and_picks_top_active_effort() {
        let board = parse_leaderboard(&sample_html(), "2026-12-06").unwrap();
        assert_eq!(board.index, "AA Index v5.0.2");
        assert_eq!(board.entries.len(), 7);
        let fable = board
            .lookup(
                &named_card("Claude Fable 5.2", Some("claude-fable-5-2")),
                None,
            )
            .unwrap();
        assert_eq!(fable.score, "64.8");
        assert_eq!(fable.effort.as_deref(), Some("Max"));
        assert_eq!(fable.slug, "claude-fable-5-2");
        let glm = board
            .lookup(&named_card("GLM-5.4", Some("glm-5.4")), None)
            .unwrap();
        assert_eq!(glm.score, "41.7");
    }

    #[test]
    fn matches_org_prefixed_ids_and_refuses_unlisted_models() {
        let board = parse_leaderboard(&sample_html(), "2026-12-06").unwrap();
        let astra = board
            .lookup(&named_card("GPT-6.2 Astra", Some("gpt-6.2-astra")), None)
            .unwrap();
        assert_eq!(astra.score, "62.2");
        let inkling = board
            .lookup(
                &named_card("Inkling 2 Mini", Some("thinkingmachines/Inkling-2-Mini")),
                None,
            )
            .unwrap();
        assert_eq!(inkling.score, "20.1");
        assert_eq!(inkling.effort, None);
        let qwen = board
            .lookup(
                &named_card("Qwen4-35B-A3B", Some("Qwen/Qwen4-35B-A3B")),
                None,
            )
            .unwrap();
        assert_eq!(qwen.score, "24.7");
        assert_eq!(qwen.effort.as_deref(), Some("Xhigh"));
        let mythos = named_card("Claude Mythos 5.2", Some("claude-mythos-5-2"));
        assert_eq!(board.lookup(&mythos, None), None);
        assert_eq!(
            board
                .lookup(&mythos, Some("claude-fable-5-2"))
                .unwrap()
                .score,
            "64.8"
        );
    }
}
