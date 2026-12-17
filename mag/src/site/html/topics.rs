use super::front::{LEFT, RIGHT};
use super::{educate_reader_quotes, prose, Layout, Page};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Guides {
    guide: Vec<Guide>,
}

#[derive(Deserialize)]
pub(super) struct Guide {
    pub slug: String,
    pub title: String,
    pub dek: String,
    pub sections: Vec<Section>,
}

#[derive(Deserialize)]
pub(super) struct Section {
    pub anchor: String,
    pub question: String,
    pub answer: String,
    pub read: [String; 2],
}

pub(super) fn load() -> Result<Vec<Guide>> {
    let guides: Guides = toml::from_str(include_str!("../../../assets/guides.toml"))?;
    Ok(guides.guide)
}

impl Guide {
    pub fn path(&self) -> String {
        format!("guides/{}/", self.slug)
    }

    fn schema(&self, base: &str) -> Value {
        let questions: Vec<_> = self.sections.iter().map(|part| {
            let url = format!("{base}/{}#{}",self.path(),part.anchor);
            let citations = part.read.each_ref().map(|path| json!({"@type":"Article","@id":format!("{base}/{path}"),"url":format!("{base}/{path}")}));
            json!({
                "@type":"Question", "@id":url, "url":url,
                "name":educate_reader_quotes(&part.question),
                "acceptedAnswer":{"@type":"Answer", "text":educate_reader_quotes(&part.answer), "citation":citations}
            })
        }).collect();
        json!({"@type":"FAQPage", "name":educate_reader_quotes(&self.title), "mainEntity":questions})
    }
}

fn slug(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|c| c.is_ascii_lowercase() || c == b'-')
}

fn entry(path: &str, title: &str, description: &str, body: String, layout: Layout) -> Page {
    Page {
        path: path.to_string(),
        language: "en".to_string(),
        title: title.to_string(),
        description: description.to_string(),
        image: None,
        alternate: None,
        schema: serde_json::json!({"@type":"CollectionPage"}),
        layout,
        body,
    }
}

fn section(
    guide: &Guide,
    part: &Section,
    stories: &BTreeMap<String, usize>,
    pages: &mut [Page],
) -> Result<String> {
    let mut links = String::new();
    let [first, second] = &part.read;
    ensure!(first != second, "Repeated reading for {}", part.question);
    for (source, related) in [(first, second), (second, first)] {
        let index = |path: &str| {
            stories
                .get(path)
                .copied()
                .with_context(|| format!("guides.toml: missing article {path}"))
        };
        let other = &pages[index(related)?];
        let next = prose(
            other.schema["headline"]
                .as_str()
                .context("Missing headline")?,
        );
        let story = &mut pages[index(source)?];
        let headline = prose(
            story.schema["headline"]
                .as_str()
                .context("Missing headline")?,
        );
        let issue = prose(
            story.schema["isPartOf"]["name"]
                .as_str()
                .context("Missing issue")?,
        );
        links += &format!(
            r#"<li><a href="../../{source}"><span class="mono">{issue}</span>{headline} {RIGHT}</a></li>"#
        );
        story.body += &format!(
            r#"<aside class="related"><h2 class="kicker">More on <a href="../../guides/{}/#{}">{}</a></h2><a href="../../{related}">{next} {RIGHT}</a></aside>"#,
            guide.slug,
            part.anchor,
            prose(&guide.title)
        );
    }
    Ok(format!(
        r##"<section id="{0}"><h2><a href="#{0}">{1}</a></h2><p>{2}</p><ul>{links}</ul></section>"##,
        part.anchor,
        prose(&part.question),
        prose(&part.answer)
    ))
}

pub(super) fn add(pages: &mut Vec<Page>, guides: &[Guide], base: &str, name: &str) -> Result<()> {
    let stories: BTreeMap<_, _> = pages
        .iter()
        .enumerate()
        .filter(|(_, p)| p.layout == Layout::Reader && p.language == "en")
        .map(|(index, p)| (p.path.clone(), index))
        .collect();
    if stories.is_empty() {
        return Ok(());
    }
    let mut slugs = BTreeSet::new();
    let mut list = String::new();
    let mut home = String::new();
    for (i, guide) in guides.iter().enumerate() {
        let id = &guide.slug;
        ensure!(
            slug(id) && slugs.insert(id),
            "Invalid or repeated guide {id}"
        );
        let title = prose(&guide.title);
        let dek = prose(&guide.dek);
        let number = format!("{:02}", i + 1);
        home += &format!(
            r#"<a href="guides/{id}/"><span class="mono">{number}</span>{title} {RIGHT}</a>"#
        );
        let mut body = format!(
            r#"<article class="section guide"><a href="../" class="back-link mono">{LEFT} Reading guides</a><h1 class="section-title">{title}</h1><p class="dek">{dek}</p>"#
        );
        let mut anchors = BTreeSet::new();
        let mut questions = String::new();
        for part in &guide.sections {
            ensure!(
                slug(&part.anchor) && anchors.insert(&part.anchor),
                "Invalid or repeated section in {id}"
            );
            body += &section(guide, part, &stories, pages)?;
            questions += &format!(
                r#"<li><a href="{id}/#{}">{} {RIGHT}</a></li>"#,
                part.anchor,
                prose(&part.question)
            );
        }
        list += &format!(
            r#"<li><a href="{id}/"><span class="kicker">Guide {number}</span><h2>{title}</h2><p class="quote">{dek}</p></a><ul class="questions">{questions}</ul></li>"#
        );
        body += "</article>";
        let mut page = entry(
            &guide.path(),
            &format!("{} · Reading guide · {name}", guide.title),
            &guide.dek,
            body,
            Layout::Topic,
        );
        page.schema = guide.schema(base);
        pages.push(page);
    }
    let front = pages
        .iter_mut()
        .find(|p| p.path.is_empty())
        .context("Missing home page")?;
    front.body += &format!(
        r#"<section class="section"><div class="section-head"><h2>Reading guides</h2><a class="text-button" href="guides/">All guides {RIGHT}</a></div><div class="guide-list">{home}</div></section>"#
    );
    pages.push(entry("guides/", &format!("Software engineering and AI reading guides · {name}"),
        "Explore software testing, AI code review, agent memory and distributed systems with short answers and reading lists from across the magazine.",
        format!(r#"<section class="section guide-index"><h1 class="section-title">Reading guides</h1><ol class="hits">{list}</ol></section>"#), Layout::Topics));
    Ok(())
}
