mod agents;
pub(super) mod front;
mod metadata;
mod palette;
mod reading;
mod topics;
use super::images::Image;
use super::{Issue, SiteConfig};
use crate::model::doc::{
    code_display, educate_reader_quotes, inline_text, parse_with_body, Block, Document, Inline,
};
use crate::model::kinds::ExtractStyle;
use crate::model::manifest::{Article, Edition};
use crate::model::records::{Extract, Figure};
use crate::model::shared::{anchor_key, content_label, ui};
use crate::util::escape_html;
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static HTML_TAG: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new("<[^>]*>").unwrap());

const OPENER: &str = "__opener__";
const BODY_SIZES: &str = "(min-width: 44rem) 40rem, calc(100vw - 2.5rem)";
const WIDE_SIZES: &str = "(min-width: 54rem) 760px, 90vw";

pub(super) type Images = BTreeMap<PathBuf, Image>;

fn prose(value: &str) -> String {
    escape_html(&educate_reader_quotes(value))
}

fn format_note(language: &str, kind: &str) -> &'static str {
    match (kind, language == "es") {
        ("pdf", true) => "diseño A5 para imprimir",
        ("pdf", false) => "A5 print layout",
        ("epub", true) => "para lectores electrónicos",
        ("epub", false) => "for e-readers",
        ("mobi", true) => "para Kindle",
        ("mobi", false) => "for Kindle",
        (_, true) => "pliegos A4 para imprimir",
        (_, false) => "A4 print sheets",
    }
}

fn say(language: &str, key: &str) -> &'static str {
    let spanish = language == "es";
    match key {
        "read" if spanish => "Leer el número",
        "read" => "Read the issue",
        "issues" if spanish => "Números",
        "issues" => "Issues",
        "get" if spanish => "Obtener el número",
        "get" => "Get the issue",
        "getn" if spanish => "Obtener",
        "getn" => "Get",
        "back" if spanish => "Volver al",
        "back" => "Back to",
        "original" if spanish => "Leer el original",
        "original" => "Read the original",
        "next" if spanish => "Siguiente",
        "next" => "Next",
        "previous" if spanish => "Anterior",
        "previous" => "Previous",
        "search" if spanish => "Buscar",
        "search" => "Search",
        "ask" if spanish => "Buscar artículos y cartas de modelos",
        "ask" => "Search stories, answers and models",
        "none" if spanish => "Sin resultados.",
        "none" => "No results.",
        "copy" if spanish => "Copiar enlace",
        "copy" => "Copy link",
        "copied" if spanish => "Enlace copiado",
        "copied" => "Link copied",
        "nocopy" if spanish => "Copiá el enlace a mano",
        "nocopy" => "Copy the link by hand",
        "exact" if spanish => "Entre comillas, \"la frase exacta\".",
        "exact" => "Put \"quotes\" around an exact phrase.",
        "loading" if spanish => "Cargando el índice…",
        "loading" => "Loading the index…",
        "lost" if spanish => "Esta página no existe.",
        "lost" => "This page does not exist.",
        "home" if spanish => "Volver a la portada",
        "home" => "Back to the front page",
        "tagline" if spanish => "Una revista sobre software e IA",
        "tagline" => "A magazine about software and AI",
        "name" if spanish => "Español",
        _ => "English",
    }
}

pub(super) fn date(language: &str, iso: &str) -> String {
    const EN: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const ES: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    let parts: Vec<usize> = iso.split('-').filter_map(|p| p.parse().ok()).collect();
    let [year, month @ 1..=12, day] = parts[..] else {
        return iso.to_string();
    };
    match language {
        "es" => format!("{day} de {} de {year}", ES[month - 1]),
        _ => format!("{day} {} {year}", EN[month - 1]),
    }
}

fn megabytes(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1_000_000.0;
    match megabytes < 10.0 {
        true => format!("{megabytes:.1} MB"),
        false => format!("{megabytes:.0} MB"),
    }
}

const SPRITE: &str = "<svg width=\"0\" height=\"0\" style=\"position:absolute\" aria-hidden=\"true\"><defs>\
<symbol id=\"g-pdf\" viewBox=\"0 0 24 24\"><path d=\"M6 2.75h8.5L19.25 7.5V21.25H6z M14.25 2.75V7.75h5M12.5 11v6m-3-3 3 3 3-3\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/></symbol>\
<symbol id=\"g-booklet\" viewBox=\"0 0 24 24\"><path d=\"M12 6.5 3 4v14l9 2.5 9-2.5V4zM12 6.5v14\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/></symbol>\
<symbol id=\"g-epub\" viewBox=\"0 0 24 24\"><path d=\"M2.75 5.5C6 4.5 9.5 4.5 12 6.5c2.5-2 6-2 9.25-1v13c-3.25-1-6.75-1-9.25 1-2.5-2-6-2-9.25-1zM12 6.5v13\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/></symbol>\
<symbol id=\"g-mobi\" viewBox=\"0 0 24 24\"><path d=\"M6 2.75h12a1.25 1.25 0 0 1 1.25 1.25v16a1.25 1.25 0 0 1-1.25 1.25H6A1.25 1.25 0 0 1 4.75 20V4A1.25 1.25 0 0 1 6 2.75zM7.75 6h8.5v10h-8.5zM10.5 18.75h3\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/></symbol>\
<symbol id=\"g-down\" viewBox=\"0 0 24 24\"><path d=\"M12 4v13m-5-5 5 5 5-5M5 20.25h14\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></symbol>\
</defs></svg>\n";

pub struct Piece<'a> {
    pub slug: String,
    pub kicker: String,
    pub title: String,
    pub author: String,
    pub label: String,
    pub article: Option<&'a Article>,
    pub document: Document,
    markdown: String,
}

fn read(path: &Path) -> Result<(Document, String)> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("reading manuscript {}", path.display()))?;
    parse_with_body(&text)
}

pub fn pieces(edition: &Edition) -> Result<Vec<Piece<'_>>> {
    let language = &edition.language;
    let mut out = Vec::new();
    if let Some(editorial) = &edition.editorial {
        let (document, markdown) = read(&editorial.path)?;
        out.push(Piece {
            slug: "editorial".to_string(),
            kicker: editorial.label.clone(),
            title: editorial.title.clone(),
            author: editorial.byline.clone(),
            label: String::new(),
            article: None,
            document,
            markdown,
        });
    }
    for (index, article) in edition.articles.iter().enumerate() {
        let (document, markdown) = read(&article.manuscript)?;
        let label = content_label(language, &document.metadata, article.content_mode.as_str());
        out.push(Piece {
            slug: article.id.clone(),
            kicker: format!("{} {:02} · {label}", ui(language, "feature"), index + 1),
            title: article.title.clone(),
            author: article.author.clone(),
            label: label.clone(),
            article: Some(article),
            document,
            markdown,
        });
    }
    for (index, section) in edition.sections.iter().enumerate() {
        let (document, markdown) = read(&section.path)?;
        out.push(Piece {
            slug: format!("section-{}", index + 1),
            kicker: ui(language, &section.kind),
            title: section.title.clone(),
            author: String::new(),
            label: String::new(),
            article: None,
            document,
            markdown,
        });
    }
    Ok(out)
}

pub fn art_paths(edition: &Edition) -> Vec<PathBuf> {
    let art = edition.articles.iter().flat_map(|article| {
        let figures = article.figures.iter().map(|f| f.path.clone());
        let opener = article.opener_art.iter().map(|o| o.path.clone());
        let card = article.cards.iter().filter_map(|c| c.image.clone());
        opener
            .chain(card)
            .chain(article.tail_art.clone())
            .chain(figures)
    });
    edition.cover_art.clone().into_iter().chain(art).collect()
}

pub fn image_paths(issues: &[Issue]) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = issues
        .iter()
        .flat_map(|issue| &issue.editions)
        .flat_map(art_paths)
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

struct Ctx<'a> {
    root: String,
    images: &'a Images,
    epub: bool,
}

impl Ctx<'_> {
    fn picture(&self, path: &Path, alt: &str, sizes: &str, eager: bool) -> String {
        let image = &self.images[path];
        if self.epub {
            return format!(
                "<img src=\"{}{}\" width=\"{}\" height=\"{}\" alt=\"{}\"/>",
                self.root,
                image.src(),
                image.width,
                image.height,
                escape_html(alt)
            );
        }
        let srcset: Vec<String> = image
            .variants
            .iter()
            .map(|(name, width)| format!("{}{name} {width}w", self.root))
            .collect();
        let loading = match eager {
            true => "fetchpriority=\"high\"",
            false => "loading=\"lazy\"",
        };
        format!(
            "<img src=\"{}{}\" srcset=\"{}\" sizes=\"{sizes}\" width=\"{}\" height=\"{}\" alt=\"{}\" {loading} decoding=\"async\">",
            self.root,
            image.src(),
            srcset.join(", "),
            image.width,
            image.height,
            escape_html(alt)
        )
    }

    fn zoomable(&self, path: &Path, alt: &str, sizes: &str) -> String {
        if self.epub {
            return self.picture(path, alt, sizes, false);
        }
        format!(
            "<a class=\"zoom\" href=\"{}{}\">{}</a>",
            self.root,
            self.images[path].full(),
            self.picture(path, alt, sizes, false)
        )
    }

    fn figure(&self, language: &str, figure: &Figure) -> String {
        let label = match self.epub {
            true => String::new(),
            false => format!(
                "<span class=\"fig-label\">{}</span>",
                escape_html(&ui(language, "figure"))
            ),
        };
        let credit = match figure.credit.trim() {
            "" => String::new(),
            credit => format!(" <span class=\"credit\">{}</span>", prose(credit)),
        };
        format!(
            "<figure class=\"figure\" id=\"figure-{}\">{}<figcaption>{label}{}{credit}</figcaption></figure>",
            escape_html(&figure.id),
            self.zoomable(&figure.path, &figure.alt_text, BODY_SIZES),
            prose(&figure.caption)
        )
    }

    fn extract(&self, language: &str, extract: &Extract) -> String {
        let body = match extract.style {
            ExtractStyle::Code => format!(
                "<pre><code>{}</code></pre>",
                escape_html(&code_display(&extract.text))
            ),
            ExtractStyle::Quote => format!(
                "<blockquote>{}</blockquote>",
                extract
                    .text
                    .split("\n\n")
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(|p| format!("<p>{}</p>", escape_html(p)))
                    .collect::<String>()
            ),
        };
        format!(
            "<figure class=\"extract\" id=\"extract-{}\"><p class=\"extract-label\">{}</p>{body}<figcaption>{}</figcaption></figure>",
            escape_html(&extract.id),
            escape_html(&ui(language, "verbatim")),
            prose(&extract.caption)
        )
    }
}

fn inline(inlines: &[Inline], epub: bool) -> String {
    inlines
        .iter()
        .map(|item| match item {
            Inline::Text(value) => prose(value),
            Inline::Emphasis(children) => format!("<em>{}</em>", inline(children, epub)),
            Inline::Strong(children) => format!("<strong>{}</strong>", inline(children, epub)),
            Inline::Code(value) => format!("<code>{}</code>", escape_html(value)),
            Inline::Link {
                destination,
                title,
                children,
            } => format!(
                "<a href=\"{}\"{}>{}</a>",
                escape_html(destination),
                title
                    .as_deref()
                    .map(|t| format!(" title=\"{}\"", escape_html(t)))
                    .unwrap_or_default(),
                inline(children, epub)
            ),
            Inline::LineBreak { hard: true } if epub => "<br/>\n".to_string(),
            Inline::LineBreak { hard: true } => "<br>\n".to_string(),
            Inline::LineBreak { hard: false } => "\n".to_string(),
        })
        .collect()
}

fn code(code: &str, info: &str) -> Result<String> {
    let language = info.split_whitespace().next().unwrap_or("");
    let class = match language {
        "" => String::new(),
        language => format!(" class=\"language-{}\"", escape_html(language)),
    };
    let code = &code_display(code);
    let tail = &code[code.trim_end_matches('\n').len()..];
    Ok(format!(
        "<pre><code{class}>{}{tail}</code></pre>",
        crate::highlight::html(code, crate::highlight::language(code, language))?
    ))
}

fn heading(level: u8, children: &[Inline], epub: bool, id: &str) -> String {
    let level = level.clamp(2, 6);
    format!("<h{level}{id}>{}</h{level}>", inline(children, epub))
}

fn block(item: &Block, class: &str, epub: bool) -> Result<String> {
    Ok(match item {
        Block::Heading { level, children } => heading(*level, children, epub, ""),
        Block::Paragraph(children) if !class.is_empty() => {
            format!("<p class=\"{class}\">{}</p>", inline(children, epub))
        }
        Block::Paragraph(children) => format!("<p>{}</p>", inline(children, epub)),
        Block::FencedCode { code: text, info } => code(text, info)?,
        Block::Quote(children) => format!("<blockquote>{}</blockquote>", blocks(children, epub)?),
        Block::List {
            ordered,
            start,
            items,
        } => {
            let (tag, start) = match (*ordered, *start) {
                (false, _) => ("ul", String::new()),
                (true, 1) => ("ol", String::new()),
                (true, n) => ("ol", format!(" start=\"{n}\"")),
            };
            let items = items
                .iter()
                .map(|item| Ok(format!("<li>{}</li>", blocks(item, epub)?)))
                .collect::<Result<String>>()?;
            format!("<{tag}{start}>{items}</{tag}>")
        }
        Block::HorizontalRule if epub => "<hr/>".to_string(),
        Block::HorizontalRule => "<hr>".to_string(),
        Block::Table(rows) => table(rows, epub),
    })
}

fn table(rows: &[Vec<Vec<Inline>>], epub: bool) -> String {
    let row = |cells: &Vec<Vec<Inline>>, tag: &str| {
        let cells: String = cells
            .iter()
            .map(|cell| format!("<{tag}>{}</{tag}>", inline(cell, epub)))
            .collect();
        format!("<tr>{cells}</tr>")
    };
    let (head, body) = rows
        .split_first()
        .map_or((String::new(), &[][..]), |(head, body)| {
            (row(head, "th"), body)
        });
    let body: String = body.iter().map(|cells| row(cells, "td")).collect();
    format!("<table><thead>{head}</thead><tbody>{body}</tbody></table>")
}

fn blocks(items: &[Block], epub: bool) -> Result<String> {
    items.iter().map(|item| block(item, "", epub)).collect()
}

fn anchored(ctx: &Ctx, language: &str, article: Option<&Article>, key: &str) -> String {
    let Some(article) = article else {
        return String::new();
    };
    let figures = article
        .figures
        .iter()
        .filter(|f| anchor_key(&f.anchor) == key)
        .map(|f| ctx.figure(language, f));
    let extracts = article
        .extracts
        .iter()
        .filter(|e| anchor_key(&e.anchor) == key)
        .map(|e| ctx.extract(language, e));
    figures.chain(extracts).collect::<Vec<_>>().join("\n")
}

fn opener(ctx: &Ctx, piece: &Piece) -> String {
    let cards = piece.article.map(card_images).unwrap_or_default();
    if !cards.is_empty() {
        return cards
            .iter()
            .map(|(image, name)| {
                format!(
                    "<figure class=\"opener card\" style=\"max-width: 26rem; margin: 0 auto 1.5em;\">{}</figure>",
                    ctx.picture(image, &format!("Model card: {name}"), WIDE_SIZES, true)
                )
            })
            .collect();
    }
    piece
        .article
        .and_then(|a| a.opener_art.as_ref())
        .map(|o| {
            format!(
                "<figure class=\"opener\">{}</figure>",
                ctx.picture(&o.path, &o.alt_text, WIDE_SIZES, true)
            )
        })
        .unwrap_or_default()
}

fn card_images(article: &Article) -> Vec<(&Path, &str)> {
    article
        .cards
        .iter()
        .filter_map(|c| Some((c.image.as_deref()?, c.card.name.as_str())))
        .collect()
}

pub(super) fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in name.chars() {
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

fn body(ctx: &Ctx, language: &str, piece: &Piece) -> Result<String> {
    body_inner(ctx, language, piece, true)
}

fn body_inner(ctx: &Ctx, language: &str, piece: &Piece, with_opener: bool) -> Result<String> {
    let mut out = Vec::new();
    let lead = matches!(piece.document.blocks.first(), Some(Block::Paragraph(_)));
    if !lead {
        if with_opener {
            out.push(opener(ctx, piece));
        }
        out.push(anchored(ctx, language, piece.article, &anchor_key(OPENER)));
    }
    let mut outline = reading::Outline::default();
    let mut capped = false;
    for (index, item) in piece.document.blocks.iter().enumerate() {
        let is_paragraph = matches!(item, Block::Paragraph(_));
        let class = match (index, is_paragraph && !capped) {
            (0, _) => "standfirst",
            (_, true) => "first",
            _ => "",
        };
        capped |= is_paragraph && index > 0;
        if let Block::Heading { level, children } = item {
            let attr = if ctx.epub {
                String::new()
            } else {
                let id = outline.add(*level <= 2, out.len(), &reader_text(children));
                format!(r#" id="{id}""#)
            };
            out.push(heading(*level, children, ctx.epub, &attr));
        } else {
            out.push(block(item, class, ctx.epub)?);
        }
        if index == 0 && lead {
            if with_opener {
                out.push(opener(ctx, piece));
            }
            out.push(anchored(ctx, language, piece.article, &anchor_key(OPENER)));
        }
        if let Block::Heading { children, .. } = item {
            let key = anchor_key(&inline_text(children));
            out.push(anchored(ctx, language, piece.article, &key));
        }
    }
    outline.insert(&mut out, language);
    Ok(out
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n"))
}

pub(super) fn render_rewritten_piece(
    language: &str,
    issue_label: &str,
    piece: &Piece,
    images: &Images,
    root: &str,
) -> Result<String> {
    let ctx = Ctx {
        root: root.to_string(),
        images,
        epub: false,
    };
    let dateline = piece
        .article
        .and_then(|a| a.dateline.as_deref())
        .filter(|d| !d.is_empty())
        .map(|d| format!(" · {}", escape_html(d)))
        .unwrap_or_default();
    let head = format!(
        r#"<p class="kicker">{} · {}{dateline}</p><h2>{}</h2>{}"#,
        escape_html(issue_label),
        prose(&piece.kicker),
        prose(&piece.title),
        credits(language, piece)
    );
    let source = source_link(language, piece);
    let content = body_inner(&ctx, language, piece, false)?;
    let tail = article_tail(&ctx, language, piece.article);
    let html = format!(
        "<article class=\"piece card-article\">\n<header class=\"piece-head card-article-head\">{head}</header>\n<div class=\"prose\">{content}\n{tail}{source}</div>\n</article>"
    );
    let missing = dropped(piece, &html);
    anyhow::ensure!(
        missing.is_empty(),
        "the card page for {} drops {} block(s) of its manuscript:\n  {}",
        piece.slug,
        missing.len(),
        missing.join("\n  ")
    );
    Ok(html)
}

fn markup_free(html: &str) -> String {
    HTML_TAG
        .replace_all(html, "")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn reader_text(inlines: &[Inline]) -> String {
    inlines
        .iter()
        .map(|item| match item {
            Inline::Text(value) => educate_reader_quotes(value),
            Inline::Code(value) => value.clone(),
            Inline::Emphasis(children) | Inline::Strong(children) => reader_text(children),
            Inline::Link { children, .. } => reader_text(children),
            Inline::LineBreak { .. } => " ".to_string(),
        })
        .collect()
}

fn expected(item: &Block, out: &mut Vec<(String, bool)>) {
    match item {
        Block::Heading { children, .. } | Block::Paragraph(children) => {
            out.push((reader_text(children), false));
        }
        Block::FencedCode { code, .. } => out.push((code_display(code), true)),
        Block::Quote(children) => children.iter().for_each(|c| expected(c, out)),
        Block::List { items, .. } => items.iter().flatten().for_each(|c| expected(c, out)),
        Block::HorizontalRule => {}
        Block::Table(rows) => rows
            .iter()
            .flatten()
            .for_each(|cell| out.push((reader_text(cell), false))),
    }
}

fn piece_text(piece: &Piece) -> String {
    let mut out = Vec::new();
    for block in &piece.document.blocks {
        expected(block, &mut out);
    }
    squash(
        &out.into_iter()
            .map(|(text, _)| text)
            .collect::<Vec<_>>()
            .join(" "),
    )
}

#[derive(Serialize)]
struct Found {
    u: String,
    i: String,
    n: String,
    t: String,
    a: String,
    k: String,
    x: String,
}

fn search_index(
    language: &str,
    issued: &[&Issued],
    guides: &[topics::Guide],
    deck: &super::cards::Deck,
) -> Result<(String, String)> {
    let own = prefix(language);
    let mut rows: Vec<Found> = issued
        .iter()
        .flat_map(|one| {
            let own = own.clone();
            one.pieces.iter().map(move |piece| Found {
                u: format!(
                    "{}{}/",
                    one.dir().strip_prefix(&own).unwrap_or_default(),
                    piece.slug
                ),
                i: one.issue_label(),
                n: one.edition.title.clone(),
                t: piece.title.clone(),
                a: piece.author.clone(),
                k: piece.label.clone(),
                x: piece_text(piece),
            })
        })
        .collect();
    for guide in guides {
        rows.extend(guide.sections.iter().map(|s| Found {
            u: format!("{}#{}", guide.path(), s.anchor),
            i: "Reading guide".into(),
            n: guide.title.clone(),
            t: educate_reader_quotes(&s.question),
            a: String::new(),
            k: "ANSWER".into(),
            x: educate_reader_quotes(&s.answer),
        }));
    }
    for item in &deck.cards {
        let card = &item.card;
        let mut text = card.traits.join(" ");
        if !card.cost.is_empty() {
            text += &super::cards::pricing::summary(card, language);
        }
        rows.push(Found {
            u: format!("cards/{}/", item.slug),
            i: front::label(language, "Model card", "Carta de modelo").into(),
            n: item.released.clone(),
            t: card.name.clone(),
            a: card.lab.clone(),
            k: "CARD".into(),
            x: text,
        });
    }
    if language == "en" && !deck.cards.is_empty() {
        rows.push(Found {
            u: "model-pricing/".into(),
            i: "Model cards".into(),
            n: "Comparison".into(),
            t: "AI model API pricing and token cost calculator".into(),
            a: String::new(),
            k: "PRICING".into(),
            x: super::cards::pricing::DESCRIPTION.into(),
        });
    }
    Ok((
        format!("{own}search-index.json"),
        serde_json::to_string(&rows).context("serializing the search index")?,
    ))
}

fn recent_stories(root: &str, issued: &[&Issued]) -> String {
    issued
        .iter()
        .flat_map(|issue| issue.pieces.iter().map(move |p| (issue, p)))
        .take(6)
        .map(|(issue, piece)| {
            format!(
                r#"<li><a href="{root}{}{}/"><span class="kicker">{} · {}</span><h2>{}</h2><span class="byline">{}</span></a></li>"#,
                issue.dir(),
                escape_html(&piece.slug),
                escape_html(&issue.issue_label()),
                prose(&issue.edition.title),
                prose(&piece.title),
                prose(&piece.author)
            )
        })
        .collect()
}

fn search_page(language: &str, issued: &[&Issued]) -> Page {
    let path = format!("{}search/", prefix(language));
    let root = depth_root(&path);
    let base = format!("{root}{}", prefix(language));
    Page {
        path,
        language: language.to_string(),
        title: say(language, "search").to_string(),
        description: say(language, "ask").to_string(),
        image: None,
        alternate: None,
        schema: serde_json::Value::Null,
        layout: Layout::Search,
        body: format!(
            r#"<section class="search section" data-index="{base}search-index.json" data-base="{base}" data-noun="{noun}" data-one="{one}" data-error="{error}" data-none="{none}" data-loading="{loading}">
<h1 class="section-title">{title}</h1>
<form role="search"><input id="q" type="search" name="q" placeholder="{placeholder}" aria-label="{ask}" autocomplete="off" spellcheck="false" autofocus></form>
<div class="search-meta"><p class="hint">{exact}</p><p class="tally mono" aria-live="polite">{latest}</p></div>
<ol class="hits">{recent}</ol>
<button class="text-button more" type="button" hidden>{more}</button></section>"#,
            noun = front::label(language, "results", "resultados"),
            one = front::label(language, "result", "resultado"),
            error = front::label(
                language,
                "Search could not load. Try again.",
                "No se pudo cargar la búsqueda. Volvé a intentar."
            ),
            title = say(language, "search"),
            ask = say(language, "ask"),
            placeholder = front::label(language, "Stories, answers, models", "Artículos y modelos"),
            none = say(language, "none"),
            exact = escape_html(say(language, "exact")),
            loading = say(language, "loading"),
            latest = front::label(language, "Latest stories", "Últimos artículos"),
            recent = recent_stories(&root, issued),
            more = front::label(language, "Show more results", "Mostrar más resultados"),
        ),
    }
}

pub fn dropped(piece: &Piece, html: &str) -> Vec<String> {
    let text = markup_free(html);
    let flat = squash(&text);
    let mut want = Vec::new();
    piece
        .document
        .blocks
        .iter()
        .for_each(|b| expected(b, &mut want));
    for figure in piece.article.iter().flat_map(|a| &a.figures) {
        want.push((educate_reader_quotes(&figure.caption), false));
        if !html.contains(&format!("id=\"figure-{}\"", escape_html(&figure.id)))
            || !html.contains(&format!("alt=\"{}\"", escape_html(&figure.alt_text)))
        {
            want.push((format!("figure {}", figure.id), true));
        }
    }
    for extract in piece.article.iter().flat_map(|a| &a.extracts) {
        let verbatim = extract.style == ExtractStyle::Code;
        want.push((code_display(&extract.text), verbatim));
        want.push((educate_reader_quotes(&extract.caption), false));
    }
    want.into_iter()
        .filter(|(fragment, verbatim)| match verbatim {
            true => !text.contains(fragment.as_str()),
            false => !flat.contains(&squash(fragment)),
        })
        .map(|(fragment, _)| fragment)
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Layout {
    Home,
    Archive,
    Topics,
    Topic,
    Issue,
    Reader,
    Cards,
    Pricing,
    Card,
    About,
    Search,
    Missing,
}

impl Layout {
    fn assets(self, root: &str) -> String {
        let (sheets, scripts): (&[&str], &[&str]) = match self {
            Self::Home => (&["home"], &["home", "downloads"]),
            Self::Archive => (&["archive"], &["archive"]),
            Self::Issue => (&["issue"], &["downloads"]),
            Self::Reader => (&["reader"], &["reader"]),
            Self::Pricing => (&["cards"], &["pricing"]),
            Self::Cards => (&["cards"], &["cards"]),
            Self::Card => (&["reader", "cards"], &["cards"]),
            Self::About | Self::Topics | Self::Topic | Self::Missing => (&["info"], &[]),
            Self::Search => (&["info"], &["search"]),
        };
        let styles = std::iter::once(&"front")
            .chain(sheets)
            .map(|name| format!(r#"<link rel="stylesheet" href="{root}{name}.css">"#));
        let js = scripts
            .iter()
            .map(|name| format!(r#"<script defer src="{root}{name}.js"></script>"#));
        styles.chain(js).collect::<Vec<_>>().join("\n")
    }

    fn section(self) -> Option<Self> {
        match self {
            Self::Issue | Self::Reader => Some(Self::Archive),
            Self::Card | Self::Pricing => Some(Self::Cards),
            Self::Topic => Some(Self::Topics),
            Self::Missing => None,
            page => Some(page),
        }
    }
}

pub struct Page {
    pub path: String,
    pub language: String,
    pub title: String,
    pub description: String,
    pub(super) schema: serde_json::Value,
    pub image: Option<String>,
    pub alternate: Option<(String, String)>,
    pub(super) layout: Layout,
    pub body: String,
}

pub(super) fn depth_root(path: &str) -> String {
    "../".repeat(path.matches('/').count())
}

fn navigation(page: &Page, home: &str, logo: &str, switch: &str) -> String {
    let lang = &page.language;

    let links: String = [
        (Layout::Home, "", front::label(lang, "Home", "Inicio")),
        (Layout::Archive, "archive/", say(lang, "issues")),
        (Layout::Topics, "guides/", "Guides"),
        (Layout::Cards, "cards/", super::cards::label(lang)),
        (Layout::About, "about/", super::about::label(lang)),
    ]
    .into_iter()
    .filter(|(section, _, _)| *section != Layout::Topics || lang == "en")
    .map(|(section, url, title)| {
        let active = if page.layout == section {
            r#" class="active" aria-current="page""#
        } else if page.layout.section() == Some(section) {
            r#" class="active" aria-current="location""#
        } else {
            ""
        };
        format!(r#"<a href="{home}{url}"{active}>{title}</a>"#)
    })
    .collect();
    let slogan = front::label(
        lang,
        "A magazine about <br>software and AI",
        "Una revista sobre <br>software e IA",
    );
    let search = say(lang, "search");
    let menu = front::label(lang, "Menu", "Menú");
    format!(
        r#"<header id="masthead"><a class="brand" href="{home}">{logo}<span class="slogan">{slogan}</span></a>
<div class="tools"><nav id="pages">{links}{switch}</nav>
<a class="search-link" href="{home}search/" aria-label="{search}"><svg class="arrow" aria-hidden="true" viewBox="0 0 24 24"><path d="M16 16l5 5M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0"/></svg><span>{search}</span></a>
<button class="menu" aria-label="{menu}" aria-expanded="false" aria-controls="pages"><svg class="arrow" aria-hidden="true" viewBox="0 0 24 24"><path d="M2 7h20M2 16h20"/></svg></button></div></header>"#
    )
}

fn document(page: &Page, site: &SiteConfig, (name, logo): (&str, &str), root: &str) -> String {
    let base = site.base_url.trim_end_matches('/');
    let mut head = metadata::head(page, base, name);
    if page.path.is_empty() {
        if let Some(tag) = &site.google_site_verification {
            head.push(format!(
                r#"<meta name="google-site-verification" content="{}">"#,
                escape_html(tag)
            ));
        }
    }
    head.push(format!(
        "<link rel=\"alternate\" type=\"application/atom+xml\" title=\"{}\" href=\"{base}/{}feed.xml\">",
        escape_html(name),
        prefix(&page.language)
    ));
    let mut switch = String::new();
    if let Some((language, path)) = &page.alternate {
        head.push(format!(
            "<link rel=\"alternate\" hreflang=\"{language}\" href=\"{base}/{path}\">"
        ));
        switch = format!(
            "<a class=\"switch\" hreflang=\"{language}\" lang=\"{language}\" href=\"{root}{path}\">{}</a>",
            say(language, "name")
        );
    }
    let home = match format!("{root}{}", prefix(&page.language)) {
        home if home.is_empty() => "./".to_string(),
        home => home,
    };
    format!(
        "<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<meta name=\"color-scheme\" content=\"light\">\n{head}\n\
<link rel=\"icon\" href=\"{root}favicon.svg\" type=\"image/svg+xml\">\n\
<link rel=\"apple-touch-icon\" href=\"{root}apple-touch-icon.png\">\n\
<link rel=\"preload\" href=\"{root}fonts/Geist-Variable.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n\
<link rel=\"preload\" href=\"{root}fonts/ArchivoCondensed-Bold.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n\
<link rel=\"stylesheet\" href=\"{root}site.css\">\n<script defer src=\"{root}menu.js\"></script>\n{assets}\n</head>\n<body>\n{SPRITE}\
{nav}\n\
<main>\n{body}\n</main>\n\
<footer class=\"colophon\"><a href=\"{home}\"><img src=\"{root}favicon.svg\" alt=\"{name}\"></a><span>{tagline}</span><a class=\"mono\" href=\"{home}about/\">{about}</a><a class=\"mono\" href=\"{home}feed.xml\">RSS</a>{markdown}<a class=\"mono\" href=\"{home}llms.txt\">{agents}</a></footer>\n</body>\n</html>\n",
        assets=page.layout.assets(root),
        nav=navigation(page,&home,logo,&switch),
        lang = escape_html(&page.language),
        head = head.join("\n"),
        name = escape_html(name),
        about = super::about::label(&page.language),
        tagline = say(&page.language, "tagline"),
        markdown = if page.has_markdown() { r#"<a class="mono" type="text/markdown" href="index.md">Markdown</a>"# } else { "" },
        agents = front::label(&page.language, "For agents", "Para agentes"),
        body = page.body,
    )
}

pub(super) fn prefix(language: &str) -> String {
    match language {
        "en" => String::new(),
        other => format!("{other}/"),
    }
}

fn summary(document: &Document, fallback: &str) -> String {
    let mut text = String::new();
    for item in &document.blocks {
        let Block::Paragraph(children) = item else {
            continue;
        };
        let paragraph = squash(&reader_text(children));
        if paragraph.len() < 80 && paragraph.contains(" · ") {
            continue;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&paragraph);
        if text.chars().count() >= 100 {
            break;
        }
    }
    if text.is_empty() {
        return educate_reader_quotes(fallback);
    }
    if text.chars().count() <= 200 {
        return text;
    }
    let cut: String = text.chars().take(200).collect();
    let last = cut
        .rmatch_indices(['.', '?', '!'])
        .find(|(i, _)| cut[..*i].chars().count() >= 75 && cut[*i + 1..].starts_with(' '));
    if let Some((index, _)) = last {
        return cut[..=index].to_string();
    }
    format!(
        "{}…",
        cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head)
    )
}

pub(super) struct Issued<'a> {
    pub(super) edition: &'a Edition,
    pub(super) pieces: Vec<Piece<'a>>,
    pub(super) assets: Option<&'a super::Assets>,
    pub(super) others: Vec<&'a str>,
}

impl Issued<'_> {
    pub(super) fn dir(&self) -> String {
        issue_dir(self.edition)
    }

    pub(super) fn issue_label(&self) -> String {
        format!(
            "{} {}",
            ui(&self.edition.language, "issue"),
            self.edition.issue_number
        )
    }

    fn subtitle(&self) -> String {
        self.edition.subtitle.clone()
    }

    pub(super) fn cover_image(&self, images: &Images) -> Option<String> {
        let art = self.edition.cover_art.as_deref()?;
        Some(images[art].large().to_string())
    }

    fn alternate(&self, path: &str) -> Option<(String, String)> {
        let other = self.others.first()?;
        let own = prefix(&self.edition.language);
        Some((
            other.to_string(),
            format!(
                "{}{}",
                prefix(other),
                path.strip_prefix(&own).unwrap_or(path)
            ),
        ))
    }
}

pub fn issue_dir(edition: &Edition) -> String {
    format!("{}{}/", prefix(&edition.language), edition.id)
}

fn mime(kind: &str) -> &'static str {
    match kind {
        "pdf" => "application/pdf",
        "booklet" => "application/zip",
        "mobi" => "application/x-mobipocket-ebook",
        _ => "application/epub+zip",
    }
}

fn download(language: &str, kind: &str, asset: &super::Asset) -> String {
    format!(
        "<a class=\"btn\" href=\"{}\" type=\"{}\" download><svg class=\"glyph\" aria-hidden=\"true\"><use href=\"#g-{kind}\"/></svg><span class=\"btn-text\"><span class=\"btn-label\">{}</span><span class=\"btn-meta\">{}, {}</span></span><svg class=\"btn-arrow\" aria-hidden=\"true\"><use href=\"#g-down\"/></svg></a>",
        escape_html(&asset.download_url()),
        mime(kind),
        kind.to_uppercase(),
        megabytes(asset.bytes),
        format_note(language, kind)
    )
}

pub(super) fn formats(assets: Option<&super::Assets>) -> Vec<(&'static str, &super::Asset)> {
    let Some(assets) = assets else {
        return Vec::new();
    };
    [
        ("pdf", &assets.pdf),
        ("epub", &assets.epub),
        ("mobi", &assets.mobi),
        ("booklet", &assets.booklet),
    ]
    .into_iter()
    .filter_map(|(kind, asset)| Some((kind, asset.as_ref()?)))
    .collect()
}

fn get_issue(language: &str, assets: Option<&super::Assets>, heading: &str) -> String {
    let found = formats(assets);
    let solo = match found.len() {
        1 => " solo",
        3 => " trio",
        _ => "",
    };
    let buttons: String = found
        .into_iter()
        .map(|(kind, asset)| download(language, kind, asset))
        .collect();
    match buttons.is_empty() {
        true => String::new(),
        false => format!(
            "<div class=\"getissue\" id=\"get\"><h2 class=\"getissue-title\">{}</h2><div class=\"btns{solo}\">{buttons}</div></div>\n",
            heading
        ),
    }
}

fn front_download(language: &str, issues: &[(String, Option<&super::Assets>)]) -> String {
    let found = issues
        .iter()
        .enumerate()
        .find_map(|(index, (name, assets))| {
            let heading = match index {
                0 => say(language, "get").to_string(),
                _ => format!("{} {}", say(language, "getn"), prose(name)),
            };
            Some(get_issue(language, *assets, &heading)).filter(|block| !block.is_empty())
        });
    found.unwrap_or_default()
}

fn article_head(language: &str, piece: &Piece) -> String {
    let mut out = Vec::new();
    let dateline = piece
        .article
        .and_then(|a| a.dateline.as_deref())
        .filter(|d| !d.is_empty())
        .map(|d| format!(" · {}", escape_html(d)))
        .unwrap_or_default();
    out.push(format!(
        "<p class=\"kicker\">{}{dateline}</p>",
        prose(&piece.kicker)
    ));
    out.push(format!("<h1>{}</h1>", prose(&piece.title)));
    let credits = credits(language, piece);
    if !credits.is_empty() {
        out.push(credits);
    }
    let source = source_link(language, piece);
    if !source.is_empty() {
        out.push(source);
    }
    out.join("\n")
}

fn credits(language: &str, piece: &Piece) -> String {
    let mut out = Vec::new();
    if !piece.author.is_empty() {
        out.push(format!(
            "<p class=\"byline\">{} {}</p>",
            escape_html(&ui(language, "by")),
            prose(&piece.author)
        ));
    }
    let Some(article) = piece.article else {
        return out.join("\n");
    };
    if !article.author_note.is_empty() {
        out.push(format!(
            "<p class=\"author-note\">{}</p>",
            prose(&article.author_note)
        ));
    }
    out.join("\n")
}

fn source_link(language: &str, piece: &Piece) -> String {
    let Some(article) = piece.article else {
        return String::new();
    };
    if let Some(url) = article.source_url() {
        let host = url::Url::parse(url)
            .ok()
            .and_then(|u| {
                u.host_str()
                    .map(|h| h.trim_start_matches("www.").to_string())
            })
            .unwrap_or_default();
        return format!(
            "<p class=\"source\"><a href=\"{}\">{} <span>{}</span></a></p>",
            escape_html(url),
            say(language, "original"),
            escape_html(&host)
        );
    }
    String::new()
}

fn article_tail(ctx: &Ctx, language: &str, article: Option<&Article>) -> String {
    let Some(article) = article else {
        return String::new();
    };
    let ideas = match article.key_ideas.is_empty() {
        true => String::new(),
        false => format!(
            "<aside class=\"key-ideas\"><h2>{}</h2><ul>{}</ul></aside>\n",
            escape_html(&ui(language, "key_ideas")),
            article
                .key_ideas
                .iter()
                .map(|idea| format!("<li>{}</li>", prose(idea)))
                .collect::<String>()
        ),
    };
    let tail = article.tail_art.as_deref().map_or(String::new(), |art| {
        format!(
            "<figure class=\"tail\" aria-hidden=\"true\">{}</figure>",
            ctx.picture(art, "", BODY_SIZES, false)
        )
    });
    format!("{ideas}{tail}")
}

fn pager(issued: &Issued, index: usize) -> String {
    let language = &issued.edition.language;
    let link = |offset: isize, rel: &str, key: &str| {
        let piece = issued.pieces.get(index.checked_add_signed(offset)?)?;
        Some(format!(
            "<a rel=\"{rel}\" href=\"../{}/\"><span class=\"kicker\">{}</span>{}</a>",
            escape_html(&piece.slug),
            say(language, key),
            prose(&piece.title)
        ))
    };
    let links: Vec<String> = [link(-1, "prev", "previous"), link(1, "next", "next")]
        .into_iter()
        .flatten()
        .collect();
    format!("<nav class=\"pager\">{}</nav>", links.join(""))
}

fn piece_end(issued: &Issued) -> String {
    let language = &issued.edition.language;
    let names: Vec<String> = formats(issued.assets)
        .iter()
        .map(|(kind, _)| kind.to_uppercase())
        .collect();
    let get = match names.is_empty() {
        true => String::new(),
        false => format!(
            "<a class=\"dl\" href=\"../#get\"><svg class=\"glyph\" aria-hidden=\"true\"><use href=\"#g-down\"/></svg>{}: {}</a>",
            say(language, "get"),
            names.join(", ")
        ),
    };
    format!(
        "<div class=\"piece-end\"><a class=\"back\" href=\"../\">{} {}, {}</a>{get}</div>\n",
        say(language, "back"),
        escape_html(&issued.issue_label()),
        prose(&issued.edition.title)
    )
}

fn piece_page(issued: &Issued, index: usize, images: &Images) -> Result<Page> {
    let piece = &issued.pieces[index];
    let path = format!("{}{}/", issued.dir(), piece.slug);
    let ctx = Ctx {
        root: depth_root(&path),
        images,
        epub: false,
    };
    let language = &issued.edition.language;
    let image = piece
        .article
        .and_then(|a| {
            card_images(a)
                .first()
                .map(|(p, _)| *p)
                .or(a.opener_art.as_ref().map(|o| o.path.as_path()))
        })
        .map(|p| images[p].large().to_string())
        .or_else(|| issued.cover_image(images));
    let body = reading::article(&ctx, issued, index)?;
    let missing = dropped(piece, &body);
    anyhow::ensure!(
        missing.is_empty(),
        "the web page for {} drops {} block(s) of its manuscript:\n  {}",
        piece.slug,
        missing.len(),
        missing.join("\n  ")
    );
    let share = format!(
        "\n<script src=\"{}share.js\" data-copy=\"{}\" data-done=\"{}\" data-failed=\"{}\" defer></script>",
        ctx.root,
        say(language, "copy"),
        say(language, "copied"),
        say(language, "nocopy")
    );
    Ok(Page {
        alternate: issued.alternate(&path),
        title: format!(
            "{} · {}",
            educate_reader_quotes(&piece.title),
            issued.edition.publication_name
        ),
        description: summary(&piece.document, &piece.title),
        image,
        schema: metadata::article(issued, piece),
        layout: Layout::Reader,
        language: language.clone(),
        path,
        body: body + &share,
    })
}

pub fn chapter(edition: &Edition, piece: &Piece, images: &Images) -> Result<String> {
    let ctx = Ctx {
        root: String::new(),
        images,
        epub: true,
    };
    let language = &edition.language;
    let body = format!(
        "<article class=\"piece\">\n<header class=\"piece-head\">\n{}\n</header>\n{}\n{}\n</article>",
        article_head(language, piece),
        body(&ctx, language, piece)?,
        article_tail(&ctx, language, piece.article),
    );
    let missing = dropped(piece, &body);
    anyhow::ensure!(
        missing.is_empty(),
        "the EPUB chapter for {} drops {} block(s) of its manuscript:\n  {}",
        piece.slug,
        missing.len(),
        missing.join("\n  ")
    );
    Ok(body.replace("<br>", "<br/>").replace("<hr>", "<hr/>"))
}

pub fn title_page(edition: &Edition) -> String {
    let language = &edition.language;
    format!(
        "<section class=\"title-page\"><p class=\"kicker\">{} · {}</p>\n<h1>{}</h1>\n<p class=\"subtitle\">{}</p>\n<p class=\"masthead-name\">{}</p></section>",
        escape_html(&format!("{} {}", ui(language, "issue"), edition.issue_number)),
        date(language, &edition.publication_date),
        prose(&edition.title),
        prose(&edition.subtitle),
        escape_html(&edition.publication_name)
    )
}

fn lost_page(name: &str) -> Page {
    Page {
        path: "404.html".to_string(),
        language: "en".to_string(),
        title: format!("404 · {name}"),
        description: say("en", "lost").to_string(),
        image: None,
        alternate: None,
        schema: serde_json::Value::Null,
        layout: Layout::Missing,
        body: format!(
            "<section class=\"section lost\"><h1>404</h1><p>{}</p><a class=\"action\" href=\"/\">{} {}</a></section>",
            say("en", "lost"),
            say("en", "home"),front::RIGHT
        ),
    }
}

pub fn pages(
    issues: &[Issue],
    deck: &super::cards::Deck,
    images: &Images,
    (site, about): (&SiteConfig, &super::about::About),
    name: &str,
    logo: &str,
) -> Result<Vec<(String, String)>> {
    let base = site.base_url.trim_end_matches('/');
    let mut issued = Vec::new();
    for issue in issues {
        let languages: Vec<&str> = issue.editions.iter().map(|e| e.language.as_str()).collect();
        for edition in &issue.editions {
            issued.push(Issued {
                edition,
                pieces: pieces(edition)?,
                assets: issue.assets.get(&edition.language),
                others: languages
                    .iter()
                    .copied()
                    .filter(|l| *l != edition.language)
                    .collect(),
            });
        }
    }
    let mut languages: Vec<&str> = issued.iter().map(|i| i.edition.language.as_str()).collect();
    languages.sort_by_key(|l| (*l != "en", *l));
    languages.dedup();
    let guides = topics::load()?;
    let mut out = Vec::new();
    let mut indexes = Vec::new();
    for language in &languages {
        let own: Vec<&Issued> = issued
            .iter()
            .filter(|i| i.edition.language == *language)
            .collect();
        let other = languages.iter().copied().find(|l| l != language);
        out.push(front::home(language, &own, images, other, site)?);
        out.push(front::archive(language, &own, other));
        out.extend(super::cards::pages(
            language, deck, &own, images, name, other,
        )?);
        out.push(search_page(language, &own));
        let art = reading::about_art(language, &own, images);
        out.push(super::about::page(language, about, name, other, &art)?);
        let topics = if *language == "en" {
            guides.as_slice()
        } else {
            &[]
        };
        indexes.push(search_index(language, &own, topics, deck)?);
        let subtitle = super::about::lede(language, about)?;
        indexes.push(super::feed::atom(
            language,
            (site, name, subtitle),
            &own,
            deck,
            images,
        ));
        for one in &own {
            out.push(reading::issue_page(one, images, base));
            for index in 0..one.pieces.len() {
                let mut page = piece_page(one, index, images)?;
                page.body += &super::cards::related(
                    deck,
                    one,
                    &one.pieces[index].slug,
                    &depth_root(&page.path),
                );
                out.push(page);
            }
        }
        if !topics.is_empty() {
            topics::add(&mut out, topics, base, name)?;
        }
        indexes.extend(agents::files(base, &own, topics, deck));
    }
    let mut files: Vec<(String, String)> = out
        .iter()
        .map(|page| {
            let root = depth_root(&page.path);
            (
                format!("{}index.html", page.path),
                document(page, site, (name, logo), &root),
            )
        })
        .collect();
    files.push((
        "404.html".to_string(),
        document(&lost_page(name), site, (name, logo), "/"),
    ));
    files.extend(indexes);
    files.push(super::feed::sitemap(site, &out));
    files.push(super::feed::robots(site));
    for (path, body) in &mut files {
        if !path.ends_with(".md") {
            *body = web_typography(body);
        }
    }
    Ok(files)
}

fn web_typography(page: &str) -> String {
    page.replace(['\u{2011}', '\u{2010}'], "-")
}

#[cfg(test)]
mod tests {
    use super::{
        block, body, download, dropped, front_download, get_issue, web_typography, Ctx, Image,
        Piece,
    };

    #[test]
    fn hyphens_the_web_fonts_lack_print_as_plain_hyphens() {
        assert_eq!(
            web_typography("low\u{2011}resource and non\u{2010}breaking"),
            "low-resource and non-breaking"
        );
    }
    use crate::model::doc::{Block, Document, Inline};
    use crate::model::kinds::{ContentMode, FigureFit, FigureLayout, FigureTone};
    use crate::model::manifest::{Article, ArticleOpenerArt};
    use crate::model::records::Figure;
    use crate::site::publish_record;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    #[test]
    fn a_publish_record_links_each_language_file_with_its_hash_and_no_record_links_none() {
        let dir = std::env::temp_dir().join(format!("mag-site-pdf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("publish.yaml");
        std::fs::write(
            &path,
            "es:\n  pdf:\n    url: https://files.example/011/es/x.pdf\n    bytes: 127300000\n    sha256: abcdef0100000000000000000000000000000000000000000000000000000000\n  epub:\n    url: https://files.example/011/es/x.epub\n    bytes: 5000000\n    sha256: 0123456700000000000000000000000000000000000000000000000000000000\n",
        )
        .unwrap();
        let record = publish_record(&path).unwrap();
        let es = record.get("es").unwrap();
        let pdf = download("es", "pdf", es.pdf.as_ref().unwrap());
        assert!(pdf.contains("href=\"https://files.example/011/es/x.pdf?v=abcdef01\" type=\"application/pdf\" download>"));
        assert!(pdf.contains("<span class=\"btn-label\">PDF</span><span class=\"btn-meta\">127 MB, diseño A5 para imprimir</span>"));
        assert!(download("es", "epub", es.epub.as_ref().unwrap())
            .contains("x.epub?v=01234567\" type=\"application/epub+zip\" download>"));
        assert!(get_issue("en", record.get("none"), "Get").is_empty());
        assert!(get_issue("es", Some(es), "Get").contains("5.0 MB, para lectores electrónicos"));
        let older = [
            ("Issue 12, New".to_string(), record.get("none")),
            ("Issue 11, What Trust Costs".to_string(), Some(es)),
        ];
        let block = front_download("en", &older);
        assert!(block.contains("<h2 class=\"getissue-title\">Get Issue 11, What Trust Costs</h2>"));
        let newest = [older[1].clone(), older[0].clone()];
        assert!(front_download("es", &newest).contains(">Obtener el número</h2>"));
        assert!(publish_record(&dir.join("absent.yaml")).unwrap().is_empty());
        std::fs::write(
            &path,
            "pdfs:\n  en:\n    url: u\n    bytes: 1\n    sha256: ab\n",
        )
        .unwrap();
        let err = format!("{:#}", publish_record(&path).unwrap_err());
        assert!(
            err.contains("publish.yaml") && err.contains("old Drive format"),
            "{err}"
        );
        std::fs::write(
            &path,
            "en:\n  pdf:\n    url: u\n    bytes: 1\n    sha256: ab\n",
        )
        .unwrap();
        let err = format!("{:#}", publish_record(&path).unwrap_err());
        assert!(
            err.contains("64 lowercase hex") && err.contains("publish.yaml"),
            "{err}"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tabbed_code_reaches_the_page_as_two_column_spaces_and_still_counts_as_kept() {
        let code = "function main() {\n\tif (ok) {\n\t\treturn;\n\t}\n}\n".to_string();
        let blocks = vec![Block::FencedCode {
            code,
            info: "js".into(),
        }];
        let html: String = blocks
            .iter()
            .map(|b| block(b, "", false).unwrap())
            .collect();
        assert!(!html.contains('\t'), "{html}");
        assert!(
            super::markup_free(&html).contains("  if (ok) {\n    return;"),
            "{html}"
        );
        let piece = Piece {
            markdown: String::new(),
            slug: "x".into(),
            kicker: String::new(),
            title: String::new(),
            author: String::new(),
            label: String::new(),
            article: None,
            document: Document {
                metadata: serde_norway::Mapping::default(),
                blocks,
            },
        };
        assert!(dropped(&piece, &html).is_empty());
    }

    #[test]
    fn a_page_missing_any_manuscript_block_is_reported_and_a_whole_page_is_not() {
        let code = "fn main() {\n    println!(\"<\\\"hi\\\">\");\n}\n".to_string();
        let blocks = vec![
            Block::Paragraph(vec![
                Inline::Text("Say \"hi\" to ".into()),
                Inline::Code("\"raw\"".into()),
            ]),
            Block::Paragraph(vec![
                Inline::Text("one line".into()),
                Inline::LineBreak { hard: true },
                Inline::Text("the next".into()),
            ]),
            Block::FencedCode {
                code: code.clone(),
                info: "rust".into(),
            },
        ];
        let html: String = blocks
            .iter()
            .map(|b| block(b, "", false).unwrap())
            .collect();
        let piece = Piece {
            markdown: String::new(),
            slug: "x".into(),
            kicker: String::new(),
            title: String::new(),
            author: String::new(),
            label: String::new(),
            article: None,
            document: Document {
                metadata: serde_norway::Mapping::default(),
                blocks,
            },
        };
        assert!(dropped(&piece, &html).is_empty());
        let cut = html.replace("println", "print");
        assert_eq!(dropped(&piece, &cut), vec![code]);
    }

    #[test]
    fn opener_art_follows_the_standfirst_and_opener_figures_follow_the_art() {
        let image = || Image {
            variants: vec![("a.jpg".into(), 100)],
            width: 100,
            height: 50,
        };
        let images = BTreeMap::from([
            (PathBuf::from("art.png"), image()),
            (PathBuf::from("fig.png"), image()),
        ]);
        let ctx = Ctx {
            root: String::new(),
            images: &images,
            epub: false,
        };
        let article = Article {
            id: "a".into(),
            title: String::new(),
            short_title: String::new(),
            display_emphasis: String::new(),
            opener_variant: String::new(),
            author: String::new(),
            author_note: String::new(),
            source_ids: Vec::new(),
            manuscript: PathBuf::new(),
            content_mode: ContentMode::Article,
            figures: vec![Figure {
                id: "f1".into(),
                source_id: "s".into(),
                path: "fig.png".into(),
                caption: "cap".into(),
                credit: String::new(),
                alt_text: String::new(),
                anchor: "__opener__".into(),
                layout: FigureLayout::ColumnPlate,
                tone: FigureTone::Auto,
                fit: FigureFit::Auto,
            }],
            minimum_reader_pages: 0,
            tail_art: None,
            sources: Vec::new(),
            opener_art: Some(ArticleOpenerArt {
                path: "art.png".into(),
                alt_text: String::new(),
                credit: String::new(),
            }),
            key_ideas: Vec::new(),
            dateline: None,
            extracts: Vec::new(),
            cards: Vec::new(),
        };
        let piece = Piece {
            markdown: String::new(),
            slug: "x".into(),
            kicker: String::new(),
            title: String::new(),
            author: String::new(),
            label: String::new(),
            article: Some(&article),
            document: Document {
                metadata: serde_norway::Mapping::default(),
                blocks: vec![
                    Block::Paragraph(vec![Inline::Text("Stand".into())]),
                    Block::Paragraph(vec![Inline::Text("Later".into())]),
                ],
            },
        };
        let html = body(&ctx, "en", &piece).unwrap();
        let at = |needle: &str| html.find(needle).unwrap();
        assert!(at("Stand") < at("class=\"opener\""));
        assert!(at("class=\"opener\"") < at("id=\"figure-f1\""));
        assert!(at("id=\"figure-f1\"") < at("Later"));
        assert!(dropped(&piece, &html).is_empty());
    }

    fn assert_strict_xml(xhtml: &str) {
        let mut stack: Vec<String> = Vec::new();
        let mut idx = 0;
        let bytes = xhtml.as_bytes();
        while idx < bytes.len() {
            if bytes[idx] == b'&' {
                let semi = xhtml[idx..].find(';').expect("unterminated XML entity");
                let entity = &xhtml[idx + 1..idx + semi];
                let valid = matches!(entity, "amp" | "lt" | "gt" | "quot" | "apos")
                    || entity
                        .strip_prefix("#x")
                        .is_some_and(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_hexdigit()))
                    || entity
                        .strip_prefix('#')
                        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
                assert!(valid, "invalid XML entity &{entity}; in {xhtml}");
                idx += semi + 1;
                continue;
            }
            if bytes[idx] != b'<' {
                assert_ne!(bytes[idx], b'>');
                idx += 1;
                continue;
            }
            let close = xhtml[idx..].find('>').expect("unclosed '<'");
            let tag_body = xhtml[idx + 1..idx + close].trim();
            idx += close + 1;
            if tag_body.starts_with('?') || tag_body.starts_with('!') {
                continue;
            }
            if let Some(closing) = tag_body.strip_prefix('/') {
                let expected = stack.pop().expect("unexpected closing tag");
                assert_eq!(
                    closing.trim(),
                    expected,
                    "mismatched XML tag </{closing}> vs <{expected}>"
                );
                continue;
            }
            let self_closing = tag_body.ends_with('/');
            let core = tag_body.trim_end_matches('/').trim();
            let name = core.split_whitespace().next().expect("empty tag");
            assert!(
                !matches!(name, "br" | "hr" | "img" | "meta" | "link") || self_closing,
                "HTML void element <{name}> must be self-closed in EPUB XHTML: {xhtml}"
            );
            if !self_closing {
                stack.push(name.to_string());
            }
        }
        assert!(stack.is_empty(), "unclosed XML tags {stack:?} in {xhtml}");
    }

    #[test]
    fn epub_xhtml_is_strict_xml_and_conserves_prose_and_exact_code_blocks() {
        let md = "\
## Heading & \"Quotes\"

First line  \nsecond line with `a < b & c` and [link](https://example.com?a=1&b=2 \"T & Q\").

---

```rust
let delta = alpha \u{2212} beta;
let literal = \"&amp;lt;tag&gt;\";
```

> Quoted paragraph with \u{2013} dash.

| Col A | Col B |
| --- | --- |
| 1 < 2 | 3 & 4 |
";
        let doc = crate::model::doc::parse_publication_document(md).unwrap();
        let Block::FencedCode {
            code: parsed_code, ..
        } = &doc.blocks[3]
        else {
            panic!("expected fenced code block");
        };
        assert!(
            parsed_code.contains('\u{2212}'),
            "fenced code must preserve U+2212 verbatim"
        );
        assert!(parsed_code.contains("&amp;lt;tag&gt;"));

        let web = super::blocks(&doc.blocks, false).unwrap();
        let epub = super::blocks(&doc.blocks, true).unwrap();
        assert!(web.contains("<br>\n") && web.contains("<hr>"));
        assert!(epub.contains("<br/>\n") && epub.contains("<hr/>"));
        let wrapped = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><body>{epub}</body></html>"
        );
        assert_strict_xml(&wrapped);
    }
}
