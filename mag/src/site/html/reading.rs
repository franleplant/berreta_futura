use super::front::{label, page_label, when, DOWN, LEFT, RIGHT};
use super::{
    article_tail, body_inner, credits, depth_root, educate_reader_quotes, escape_html, get_issue,
    opener, pager, piece_end, piece_text, prose, say, source_link, ui, Ctx, Images, Issued, Layout,
    Page, Piece,
};
use crate::site::jacket_name;
use anyhow::Result;

#[derive(Default)]
pub(super) struct Outline {
    ids: std::collections::BTreeSet<String>,
    headings: Vec<(usize, String)>,
}

impl Outline {
    pub(super) fn id(&mut self, title: &str) -> String {
        let slug = super::slugify(title);
        let stem = if slug.is_empty() {
            "section".to_string()
        } else {
            format!("section-{slug}")
        };
        let mut id = stem.clone();
        let mut n = 1;
        while !self.ids.insert(id.clone()) {
            n += 1;
            id = format!("{stem}-{n}");
        }
        id
    }

    pub(super) fn add(&mut self, top: bool, position: usize, title: &str) -> String {
        let id = self.id(title);
        if top {
            self.headings.push((
                position,
                format!(r##"<li><a href="#{id}">{}</a></li>"##, escape_html(title)),
            ));
        }
        id
    }

    pub(super) fn insert(self, blocks: &mut Vec<String>, lang: &str) {
        if self.headings.len() < 3 {
            return;
        }
        let position = self.headings[0].0;
        let links: String = self.headings.into_iter().map(|(_, link)| link).collect();
        let caption = label(lang, "In this article", "En este artículo");
        blocks.insert(position,format!(r#"<details class="outline"><summary>{caption}</summary><nav aria-label="{caption}"><ol>{links}</ol></nav></details>"#));
    }
}

pub(super) fn minutes(piece: &Piece) -> usize {
    piece_text(piece)
        .split_whitespace()
        .count()
        .div_ceil(225)
        .max(1)
}

fn toolbar(issue: &Issued) -> String {
    let lang = &issue.edition.language;
    let smaller = label(lang, "Decrease text size", "Reducir el texto");
    let larger = label(lang, "Increase text size", "Ampliar el texto");
    format!(
        r#"<div class="read-toolbar"><a class="back-link mono" href="../">{LEFT} {} / {}</a>
<div class="size" hidden><button data-size="-1" aria-label="{smaller}">A&#8722;</button><button data-size="1" aria-label="{larger}">A+</button></div>
<div class="progress" aria-hidden="true"></div></div>"#,
        escape_html(&issue.issue_label()),
        escape_html(&ui(lang, "contents"))
    )
}

fn sources(language: &str, piece: &Piece) -> String {
    let Some(article) = piece.article else {
        return String::new();
    };
    let date = |source: &crate::model::spec::SourceRecord| {
        source
            .published_at
            .as_deref()
            .filter(|v| !v.is_empty())
            .map_or_else(String::new, |iso| {
                format!(
                    r#"<time class="dateline" datetime="{}">{}</time>"#,
                    escape_html(iso),
                    escape_html(&super::date(language, iso))
                )
            })
    };
    if let [source] = article.sources.as_slice() {
        return source_link(language, piece) + &date(source);
    }
    if article.sources.is_empty() {
        return String::new();
    }
    let heading = label(language, "Original sources", "Fuentes originales");
    let links: String = article
        .sources
        .iter()
        .map(|source| {
            format!(
                r#"<li><a href="{}">{}</a>{}</li>"#,
                escape_html(&source.url),
                prose(&source.title),
                date(source)
            )
        })
        .collect();
    format!(
        r#"<section class="source" id="sources"><h2 class="kicker">{heading}</h2><ol>{links}</ol></section>"#
    )
}

pub(super) fn article(ctx: &Ctx, issue: &Issued, index: usize) -> Result<String> {
    let piece = &issue.pieces[index];
    let lang = &issue.edition.language;
    let kind = if piece.label.is_empty() {
        &piece.kicker
    } else {
        &piece.label
    };
    let read = label(lang, "min read", "min de lectura");
    Ok(format!(
        r#"{toolbar}
<article class="piece reading"><header class="article-head"><span class="mono">{kind} &nbsp; / &nbsp; {minutes} {read} &nbsp; / &nbsp; <time datetime="{iso}">{published}</time></span>
<h1>{title}</h1>{credits}</header>
{opener}
<div class="prose">{content}
{tail}
{source}</div></article>
<div class="parts">{pager}{end}</div>"#,
        toolbar = toolbar(issue),
        kind = prose(kind),
        minutes = minutes(piece),
        iso = escape_html(&issue.edition.publication_date),
        published = when(issue),
        title = prose(&piece.title),
        credits = credits(lang, piece),
        opener = opener(ctx, piece),
        content = body_inner(ctx, lang, piece, false)?,
        tail = article_tail(ctx, lang, piece.article),
        source = sources(lang, piece),
        pager = pager(issue, index),
        end = piece_end(issue)
    ))
}

fn entry(ctx: &Ctx, piece: &Piece, n: usize) -> String {
    let author = if piece.author.is_empty() {
        String::new()
    } else {
        format!("{} &nbsp; · &nbsp; ", prose(&piece.author))
    };
    let thumbnail = piece
        .article
        .and_then(|a| a.opener_art.as_ref())
        .map_or_else(
            || r#"<span class="blank"></span>"#.to_string(),
            |art| ctx.picture(&art.path, "", "(max-width:760px) 20vw, 124px", false),
        );
    format!(
        r#"<li><a class="rank" href="{}/"><span class="mono">{n:02}</span><div><h3>{}</h3><p class="meta">{author}<span class="duration">{} min</span></p></div>{thumbnail}{RIGHT}</a></li>"#,
        escape_html(&piece.slug),
        prose(&piece.title),
        minutes(piece)
    )
}

fn intro(ctx: &Ctx, issue: &Issued, stories: &str, available: bool) -> String {
    let e = issue.edition;
    let lang = &e.language;
    let all = label(lang, "All issues", "Todos los números");
    let start = label(lang, "Start reading", "Empezar a leer");
    let read = issue.pieces.first().map_or_else(String::new, |p| {
        format!(
            r#"<a class="action" href="{}/">{start} {RIGHT}</a>"#,
            escape_html(&p.slug)
        )
    });
    let download = if available {
        format!(
            r##"<a class="text-button" data-download href="#get">{DOWN} {}</a>"##,
            label(lang, "Download", "Descargar")
        )
    } else {
        String::new()
    };
    let pages = page_label(issue);
    let info = if pages.is_empty() {
        stories.to_string()
    } else {
        format!("{pages} · {stories}")
    };
    format!(
        r#"<div class="issue-intro"><a href="../archive/" class="back-link mono">{LEFT} {all}</a>
<img src="{}{}" alt="{}" width="740" height="1050" fetchpriority="high">
<div><span class="mono">{} &nbsp; / &nbsp; <time datetime="{}">{}</time></span>
<h1>{}</h1><p class="meta">{info}</p>
<div class="actions">{read}{download}</div></div></div>"#,
        ctx.root,
        jacket_name(e),
        escape_html(&issue.issue_label()),
        escape_html(&issue.issue_label()),
        escape_html(&e.publication_date),
        when(issue),
        prose(&e.title)
    )
}

pub(super) fn issue_page(issue: &Issued, images: &Images, base: &str) -> Page {
    let path = issue.dir();
    let ctx = Ctx {
        root: depth_root(&path),
        images,
        epub: false,
    };
    let lang = &issue.edition.language;
    let entries: String = issue
        .pieces
        .iter()
        .enumerate()
        .map(|(index, p)| entry(&ctx, p, index + 1))
        .collect();
    let downloads = get_issue(lang, issue.assets, say(lang, "get"));
    let count = issue.pieces.len();
    let stories = format!("{count} {}", label(lang, "stories", "artículos"));
    let intro = intro(&ctx, issue, &stories, !downloads.is_empty());
    let contents = escape_html(&ui(lang, "contents"));
    let close = label(lang, "Close", "Cerrar");
    let body = format!(
        r#"<section class="section issue-grid">{intro}
<div><nav id="contents" aria-label="{contents}"><div class="section-head"><h2>{contents}</h2><span class="mono">{stories}</span></div>
<ol>{entries}</ol></nav>{downloads}</div></section>
<dialog id="downloads" aria-label="{}"><form method="dialog"><button aria-label="{close}">×</button></form></dialog>"#,
        say(lang, "get")
    );
    Page {
        path: path.clone(),
        language: lang.clone(),
        layout: Layout::Issue,
        schema: super::metadata::issue(issue, base),
        title: format!(
            "{} · {} · {}",
            issue.issue_label(),
            educate_reader_quotes(&issue.edition.title),
            issue.edition.publication_name
        ),
        description: issue.subtitle(),
        image: issue.cover_image(images),
        alternate: issue.alternate(&path),
        body,
    }
}

pub(super) fn about_art(lang: &str, issues: &[&Issued], images: &Images) -> String {
    let root = depth_root(&crate::site::about::path(lang));
    let ctx = Ctx {
        root,
        images,
        epub: false,
    };
    issues
        .iter()
        .flat_map(|i| &i.pieces)
        .find_map(|piece| piece.article?.opener_art.as_ref())
        .map_or_else(String::new, |art| {
            ctx.picture(
                &art.path,
                &art.alt_text,
                "(max-width:930px) 90vw, 520px",
                true,
            )
        })
}
