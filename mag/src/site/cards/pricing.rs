use super::{escape_html, prose, Card, Deck, Page, WebCard};
use crate::site::html::front::{label, LEFT, RIGHT};
use crate::site::html::Layout;
use serde_json::{json, Value};

pub(in crate::site) fn models(deck: &Deck, root: &str) -> Value {
    deck.cards.iter().map(|item| {
        let card = &item.card;
        let usd = |key| rate(card,key)?.strip_prefix('$')?.parse::<f64>().ok().filter(|n| n.is_finite());
        json!({
            "name":card.name, "lab":card.lab, "model_id":card.model_id, "released":item.released,
            "url":format!("{root}cards/{}/",item.slug),
            "source":item.source.as_ref().map(|s| &s.url),
            "traits":card.traits,
            "release_usd_per_million_tokens":{"input":usd("in"), "cached_input":usd("cached"), "output":usd("out")}
        })
    }).collect()
}

const COLUMNS: [(&str, &str, &str); 3] = [
    ("in", "Input", "Entrada"),
    ("cached", "Cached input", "Entrada en caché"),
    ("out", "Output", "Salida"),
];

pub(in crate::site) const DESCRIPTION: &str = "Compare AI model API prices per million tokens and estimate the cost of a workload using input, cached input and output rates at release from the magazine’s model cards.";

pub(in crate::site) fn summary(card: &Card, language: &str) -> String {
    let unit = label(
        language,
        "API pricing at release in USD per million tokens",
        "Precios de lanzamiento de la API en USD por millón de tokens",
    );
    let prices = COLUMNS
        .iter()
        .filter_map(|(key, en, es)| {
            Some(format!("{} {}", label(language, en, es), rate(card, key)?))
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(" {unit}. {prices}.")
}

fn rate<'a>(card: &'a Card, key: &str) -> Option<&'a str> {
    card.cost
        .iter()
        .find(|p| p.label == key)
        .map(|p| p.value.as_str())
}

pub(super) fn link(language: &str, root: &str) -> String {
    if language != "en" {
        return String::new();
    }
    format!(r#"<a class="text-button" href="{root}model-pricing/">Compare API prices {RIGHT}</a>"#)
}

pub(super) fn facts(item: &WebCard, language: &str, root: &str) -> String {
    let traits: String = item
        .card
        .traits
        .iter()
        .map(|t| format!("<li>{}</li>", prose(t)))
        .collect();
    let rows: String = COLUMNS
        .iter()
        .filter_map(|(key, en, es)| {
            let value = rate(&item.card, key)?;
            Some(format!(
                "<div><dt>{}</dt><dd>{}</dd></div>",
                label(language, en, es),
                escape_html(value)
            ))
        })
        .collect();
    let pricing = if rows.is_empty() {
        String::new()
    } else {
        let unit = label(
            language,
            "API prices at release · USD per million tokens",
            "Precios de lanzamiento de la API · USD por millón de tokens",
        );
        format!(
            r#"<div><h3 class="kicker">{unit}</h3><dl>{rows}</dl>{}</div>"#,
            link(language, root)
        )
    };
    format!(
        r#"<section class="model-facts"><div><h2>{}</h2><ul lang="en">{traits}</ul></div>{pricing}</section>"#,
        label(language, "Model details", "Datos del modelo")
    )
}

fn row(item: &WebCard) -> String {
    let cells: String = COLUMNS
        .iter()
        .map(|(key, _, _)| {
            let price = rate(&item.card, key).map_or_else(|| "N/A".to_string(), escape_html);
            format!("<td>{price}</td>")
        })
        .collect();
    let date = escape_html(&item.released);
    format!(
        r#"<tr><th scope="row"><a href="../cards/{}/">{}</a><small>{} · {date}</small></th>{cells}<td hidden></td></tr>"#,
        item.slug,
        prose(&item.card.name),
        prose(&item.card.lab)
    )
}

pub(super) fn page(deck: &Deck, name: &str) -> Page {
    let rows: String = deck
        .cards
        .iter()
        .filter(|item| !item.card.cost.is_empty())
        .map(row)
        .collect();
    let body = format!(
        r#"<section class="section pricing"><a class="back-link mono" href="../cards/">{LEFT} Model cards</a>
<h1 class="section-title">AI model API pricing</h1>
<p>Compare the standard rates recorded on each model card at release. Prices are in US dollars per million tokens. Follow a model name for the original announcement and check the provider for current rates.</p>
<fieldset hidden><legend>Estimate a workload</legend>
<label>Uncached input<input type="number" min="0" max="1000000000000" required value="100000"></label>
<label>Cached input<input type="number" min="0" max="1000000000000" required value="0"></label>
<label>Output<input type="number" min="0" max="1000000000000" required value="10000"></label>
<p>Enter token counts for each category. The estimate adds their costs. Token counts can differ by model.</p></fieldset>
<p role="status"></p>
<div class="scroll-table" tabindex="0" role="region" aria-label="Model price comparison">
<table><caption>Release prices in USD per million tokens</caption>
<thead><tr><th scope="col">Model and release</th><th scope="col">Input</th><th scope="col">Cached input</th><th scope="col">Output</th><th scope="col" hidden>Estimate (USD)</th></tr></thead>
<tbody>{rows}</tbody></table></div>
<p class="note">N/A means the card lacks a rate for that category. Models without recorded prices are omitted. Estimates exclude discounts, extra fees and promotional periods.</p>
<a class="text-button" href="../cards/models.json" type="application/json">Model data and release prices (JSON) {RIGHT}</a></section>"#
    );
    Page {
        path: "model-pricing/".into(),
        language: "en".into(),
        title: format!("AI model API pricing and token cost calculator · {name}"),
        description: DESCRIPTION.into(),
        schema: serde_json::json!({"@type":"WebPage"}),
        image: None,
        alternate: None,
        layout: Layout::Pricing,
        body,
    }
}
