use super::html::Page;
use crate::model::doc::educate_reader_quotes;
use crate::util::escape_html;
use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct Text {
    title: String,
    paragraphs: Vec<String>,
    creed: Vec<String>,
}

#[derive(Deserialize)]
struct Texts {
    #[serde(flatten)]
    en: Text,
    es: Option<Text>,
}

#[derive(Deserialize)]
struct Credits {
    maker: String,
    email: String,
}

#[derive(Deserialize)]
pub struct About {
    about: Texts,
    credits: Credits,
}

pub fn load(root: &Path) -> Result<About> {
    let text = fs::read_to_string(root.join("magazine.toml")).context("reading magazine.toml")?;
    toml::from_str(&text)
        .context("magazine.toml needs [about] (title, paragraphs, creed) and [credits]")
}

pub fn label(language: &str) -> &'static str {
    match language {
        "es" => "Acerca de",
        _ => "About",
    }
}

fn made(language: &str) -> &'static str {
    match language {
        "es" => "Hecha por",
        _ => "Made by",
    }
}

pub fn path(language: &str) -> String {
    match language {
        "en" => "about/".to_string(),
        other => format!("{other}/about/"),
    }
}

fn prose(value: &str) -> String {
    escape_html(&educate_reader_quotes(value))
}

pub fn lede<'a>(language: &str, about: &'a About) -> Result<&'a str> {
    let text = match language {
        "es" => about
            .about
            .es
            .as_ref()
            .context("magazine.toml needs [about.es] for the Spanish about page")?,
        _ => &about.about.en,
    };
    Ok(text
        .paragraphs
        .first()
        .context("magazine.toml [about] paragraphs is empty")?
        .as_str())
}

pub fn page(
    language: &str,
    about: &About,
    name: &str,
    other: Option<&str>,
    art: &str,
) -> Result<Page> {
    let text = match language {
        "es" => about
            .about
            .es
            .as_ref()
            .context("magazine.toml needs [about.es] for the Spanish about page")?,
        _ => &about.about.en,
    };
    let (lede, rest) = text
        .paragraphs
        .split_first()
        .context("magazine.toml [about] paragraphs is empty")?;
    let paragraphs: String = rest
        .iter()
        .map(|p| format!("<p>{}</p>\n", prose(p)))
        .collect();
    let creed: String = text
        .creed
        .iter()
        .map(|line| format!("<li>{}</li>", prose(line)))
        .collect();
    let process = super::html::front::label(language,
        "We select articles from the people building the software. Pieces marked Verbatim keep the original wording. We use AI to help condense longer pieces and draw on multiple sources for guides. Follow the source links to read the originals.",
        "Elegimos textos de quienes desarrollan el software. Los artículos marcados como Textual conservan la redacción original. Usamos IA para resumir textos extensos y consultamos varias fuentes para las guías. Los enlaces te llevan a las publicaciones originales.");
    let email = escape_html(&about.credits.email);
    Ok(Page {
        path: path(language),
        language: language.to_string(),
        title: text.title.clone(),
        description: educate_reader_quotes(lede),
        image: None,
        alternate: other.map(|o| (o.to_string(), path(o))),
        schema: serde_json::json!({"@type":"AboutPage"}),
        layout: super::html::Layout::About,
        body: format!(
            "<section class=\"section about\"><div>\n<p class=\"mono dot\">{}</p>\n<h1>{}</h1>\n<p class=\"lede\">{}</p>\n{paragraphs}<h2 class=\"kicker\">{}</h2><p>{process}</p><ul class=\"creed\">{creed}</ul>\n<p class=\"credits\">{} {} · <a href=\"mailto:{email}\">{email}</a> · <a href=\"../feed.xml\">RSS</a></p>\n</div>{art}</section>",
            label(language),
            escape_html(name),
            prose(lede),
            super::html::front::label(language, "How we edit", "Cómo editamos"),
            made(language),
            escape_html(&about.credits.maker),
        ),
    })
}
