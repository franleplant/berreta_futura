use super::{
    date, depth_root, escape_html, front_download, palette, prefix, prose, say, Ctx, Images,
    Issued, Page, Piece, SiteConfig,
};
use crate::site::{jacket_name, Home};
use anyhow::Result;

pub(in crate::site) const RIGHT: &str = r#"<svg class="arrow" aria-hidden="true" viewBox="0 0 24 24"><path d="M3 12h18M13 4l8 8-8 8"/></svg>"#;
pub(in crate::site) const LEFT: &str = r#"<svg class="arrow" aria-hidden="true" viewBox="0 0 24 24"><path d="M21 12H3M11 4l-8 8 8 8"/></svg>"#;
const OUT: &str = r#"<svg class="arrow" aria-hidden="true" viewBox="0 0 24 24"><path d="M4 20 20 4M6 4h14v14"/></svg>"#;
pub(super) const DOWN: &str = r#"<svg class="arrow" aria-hidden="true" viewBox="0 0 24 24"><path d="M12 2v13m-6-6 6 6 6-6M3 16v5h18v-5"/></svg>"#;

pub(in crate::site) fn label<'a>(lang: &str, en: &'a str, es: &'a str) -> &'a str {
    if lang == "es" {
        es
    } else {
        en
    }
}

fn number(issue: &Issued) -> String {
    let value = &issue.edition.issue_number;
    value
        .parse::<u32>()
        .map_or_else(|_| escape_html(value), |n| format!("{n:02}"))
}

pub(super) fn when(issue: &Issued) -> String {
    date(&issue.edition.language, &issue.edition.publication_date)
        .split_whitespace()
        .filter(|word| *word != "de")
        .map(|word| {
            if word.starts_with(char::is_alphabetic) {
                word.chars().take(3).collect()
            } else {
                word.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn pages(issue: &Issued) -> Option<u32> {
    Some(issue.assets?.pdf.as_ref()?.pages?.get())
}

pub(super) fn page_label(issue: &Issued) -> String {
    pages(issue).map_or_else(String::new, |n| {
        format!("{n} {}", label(&issue.edition.language, "pages", "páginas"))
    })
}

fn grid<'a>(issues: impl Iterator<Item = &'a Issued<'a>>, root: &str) -> String {
    issues.map(|issue|format!(
        r#"<a class="archive-card" href="{root}{}"><img src="{root}{}" loading="lazy" decoding="async" width="740" height="1050" alt=""><span class="mono"><b>&#8470; {}</b> &nbsp; {}</span><h3>{}</h3></a>"#,
        issue.dir(),jacket_name(issue.edition),number(issue),when(issue),prose(&issue.edition.title)
    )).collect()
}

fn downloads(issues: &[&Issued], root: &str) -> (String, String) {
    let lang = &issues[0].edition.language;
    let candidates: Vec<_> = issues
        .iter()
        .map(|i| {
            (
                format!("{}, {}", i.issue_label(), i.edition.title),
                i.assets,
            )
        })
        .collect();
    let links = front_download(lang, &candidates);
    let Some(issue) = issues.iter().find(|i| !super::formats(i.assets).is_empty()) else {
        return (String::new(), String::new());
    };
    let title = label(lang, "Download", "Descargar");
    let close = label(lang, "Close", "Cerrar");
    let trigger = format!(
        r#"<a class="text-button" href="{root}{}#get" data-download>{DOWN} {title}</a>"#,
        issue.dir()
    );
    let dialog = format!(
        r#"<dialog id="downloads" aria-label="{title}"><form method="dialog"><button aria-label="{close}">×</button></form>{links}</dialog>"#
    );
    (trigger, dialog)
}

fn hero(ctx: &Ctx, issue: &Issued, intro: &str, download: &str) -> Result<String> {
    let e = issue.edition;
    let lang = &e.language;
    let url = format!("{}{}", ctx.root, issue.dir());
    let (photo, colors) = if let Some(art) = e.cover_art.as_deref() {
        (
            ctx.picture(art, &e.title, "(max-width: 760px) 100vw, 61vw", true),
            palette::style(art)?,
        )
    } else {
        (
            format!(
                r#"<img src="{}{}" alt="{}">"#,
                ctx.root,
                jacket_name(e),
                prose(&e.title)
            ),
            String::new(),
        )
    };
    let pages = pages(issue).map_or_else(String::new, |_| {
        format!("<i></i><span>{}</span>", page_label(issue))
    });
    Ok(format!(
        r##"<section class="kinetic" style="{colors}">
<a class="pulse-photo" href="{url}">{photo}<span aria-hidden="true" class="viewfinder"><i></i><i></i><i></i><i></i></span></a>
<div class="pulse-copy"><div class="issue-meta mono"><span class="dot">{issue_label}</span><i></i><time datetime="{iso}">{when}</time>{pages}</div>
<h1 data-headline>{title}</h1><p class="intro">{intro}</p>
<div class="actions"><a class="action" href="{url}">{read} {RIGHT}</a>{download}</div></div>
<a class="roundel" href="{url}" aria-label="{issue_label}"><svg viewBox="0 0 160 160" aria-hidden="true"><defs><path id="roundel" d="M80,80m-57,0a57,57 0 1,1 114,0a57,57 0 1,1 -114,0"/></defs><text><textPath href="#roundel" textLength="356">{brand} &#10035; {latest} &#10035; </textPath></text></svg><b>{num}</b></a></section>"##,
        issue_label = escape_html(&issue.issue_label()),
        iso = escape_html(&e.publication_date),
        when = when(issue),
        title = prose(&e.title),
        intro = prose(intro),
        read = say(lang, "read"),
        brand = escape_html(&e.publication_name.to_uppercase()),
        latest = label(lang, "LATEST ISSUE", "ÚLTIMO NÚMERO"),
        num = number(issue)
    ))
}

fn stream(issue: &Issued, root: &str) -> String {
    let lang = &issue.edition.language;
    let strip:String=issue.pieces.iter().take(7).map(|p|format!(
        r##"<a href="{root}{}{}/"><svg class="spark" viewBox="0 0 100 100" aria-hidden="true"><use href="#rays"/></svg>{}</a>"##,
        issue.dir(),escape_html(&p.slug),prose(&p.title)
    )).collect();
    let rays:String=(0..10).map(|i|format!(r#"<rect x="46" width="8" height="100" transform="rotate({} 50 50)" fill="currentColor"/>"#,i*18)).collect();
    let pause = label(lang, "Pause headlines", "Pausar titulares");
    let play = label(lang, "Play headlines", "Reproducir titulares");
    format!(
        r#"<div class="stream"><svg width="0" height="0" aria-hidden="true"><defs><g id="rays">{rays}</g></defs></svg>
<button data-pause="{pause}" data-play="{play}" aria-label="{pause}"><span></span></button>
<div class="stream-mask"><div class="running"><div>{strip}</div><div aria-hidden="true">{}</div></div></div></div>"#,
        strip.replace("<a ", r#"<a tabindex="-1" "#)
    )
}

fn story(ctx: &Ctx, issue: &Issued, p: &Piece, index: usize) -> String {
    let art = p.article.and_then(|a| a.opener_art.as_ref()).map_or_else(
        || "<span></span>".to_string(),
        |art| {
            ctx.picture(
                &art.path,
                &art.alt_text,
                "(max-width: 760px) 25vw, 18vw",
                false,
            )
        },
    );
    let read = label(&issue.edition.language, "min read", "min de lectura");
    let minutes = super::reading::minutes(p);
    format!(
        r#"<a class="wide-story" href="{}{}{}/"><b>{index:02}</b>{art}<div><span class="mono">{} &nbsp; / &nbsp; {minutes} {read}</span><h3>{}</h3></div>{OUT}</a>"#,
        ctx.root,
        issue.dir(),
        escape_html(&p.slug),
        prose(&p.label),
        prose(&p.title)
    )
}

fn selection(ctx: &Ctx, issue: &Issued, home: Option<&Home>) -> String {
    let lang = &issue.edition.language;
    let mut pieces: Vec<_> = issue.pieces.iter().collect();
    pieces.sort_by_key(|p| {
        let rank = home.and_then(|h| h.stories.iter().position(|id| *id == p.slug));
        (
            rank.unwrap_or(usize::MAX),
            p.article.is_none_or(|a| a.opener_art.is_none()),
        )
    });
    let rows: String = pieces
        .iter()
        .take(4)
        .enumerate()
        .map(|(n, p)| story(ctx, issue, p, n + 1))
        .collect();
    let title = label(lang, "Selected stories", "Artículos destacados");
    let count = pieces.len();
    let all = label(lang, "All", "Ver los");
    let stories = label(lang, "stories", "artículos");
    format!(
        r#"<section class="section pulse-list"><div class="section-head"><h2>{title}</h2><a class="small-jump" href="{}{}">{all} {count} {stories} {OUT}</a></div>{rows}</section>"#,
        ctx.root,
        issue.dir()
    )
}

pub(super) fn home(
    language: &str,
    issues: &[&Issued],
    images: &Images,
    other: Option<&str>,
    site: &SiteConfig,
) -> Result<Page> {
    let path = prefix(language);
    let ctx = Ctx {
        root: depth_root(&path),
        images,
        epub: false,
    };
    let latest = issues[0];
    let edition = latest.edition;
    let feature = site
        .home
        .as_ref()
        .filter(|h| h.edition == edition.id && h.language == language);
    let intro = feature.map_or(edition.subtitle.as_str(), |h| h.intro.as_str());
    let (download, dialog) = downloads(issues, &ctx.root);
    let mut body = hero(&ctx, latest, intro, &download)?
        + &stream(latest, &ctx.root)
        + &selection(&ctx, latest, feature);
    if issues.len() > 1 {
        let back = label(language, "Back issues", "Números anteriores");
        let all = label(language, "All", "Ver los");
        let noun = label(language, "issues", "números");
        body += &format!(
            r#"<section class="section"><div class="section-head"><h2>{back}</h2><a class="text-button" href="archive/">{all} {} {noun} {RIGHT}</a></div><div class="issues preview">{}</div></section>"#,
            issues.len(),
            grid(issues.iter().copied().skip(1).take(4), &ctx.root)
        );
    }
    body += &dialog;
    Ok(Page {
        path,
        language: language.to_string(),
        schema: serde_json::json!({"@type":"WebSite"}),
        title: format!(
            "{} · {}",
            edition.publication_name,
            label(
                language,
                "A magazine about software and AI",
                "Una revista sobre software e IA"
            )
        ),
        description: format!(
            "{} {intro}",
            label(
                language,
                "Read the latest issue online or download the PDF or EPUB.",
                "Leé el último número en línea o descargá el PDF o EPUB."
            )
        ),
        image: latest.cover_image(images),
        alternate: other.map(|o| (o.to_string(), prefix(o))),
        layout: super::Layout::Home,
        body,
    })
}
const DOTS: &str = r#"<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="4"/><path stroke-width="3" stroke-linecap="round" d="M8 8h0m8 0h0m-4 4h0m4 4h0m-8 0h0"/></svg>"#;
const GRIDICON: &str = r#"<svg viewBox="0 0 16 16" width="15" height="15" fill="currentColor" aria-hidden="true"><path d="M0 0h7v7H0zm9 0h7v7H9zM0 9h7v7H0zm9 0h7v7H9z"/></svg>"#;
const SPINES: [(&str, bool); 25] = [
    ("#005f57", false),
    ("#2549ab", false),
    ("#e36524", false),
    ("#f275a3", true),
    ("#39b9ee", true),
    ("#e1321a", false),
    ("#e8dcb4", true),
    ("#fbce34", true),
    ("#c4391e", false),
    ("#34635c", false),
    ("#efb31d", true),
    ("#9a345d", false),
    ("#e1ca9a", true),
    ("#d94639", false),
    ("#2a6d90", false),
    ("#df4525", false),
    ("#f3db73", true),
    ("#ed612c", false),
    ("#183f96", false),
    ("#e99818", true),
    ("#292348", false),
    ("#d63832", false),
    ("#58acb9", true),
    ("#ffe6b8", true),
    ("#a82852", false),
];

fn metadata(issue: &Issued) -> String {
    let mut parts = vec![format!("&#8470; {}", number(issue)), when(issue)];
    if pages(issue).is_some() {
        parts.push(page_label(issue));
    }
    parts.join(" &nbsp; / &nbsp; ")
}

fn binding(root: &str, issue: &Issued, index: usize) -> String {
    let e = issue.edition;
    let n = e.id.parse::<usize>().unwrap_or(index);
    let (bg, dark) = SPINES[n % SPINES.len()];
    let fg = if dark { "#21190c" } else { "#fff2d9" };
    let title = prose(&e.title);
    let pressed = index == 0;
    let thickness = pages(issue).map_or_else(String::new, |n| format!(";--pages:{n}"));
    let select = label(&e.language, "Select", "Elegir");
    let loading = if pressed { "eager" } else { "lazy" };
    let tip = if pages(issue).is_none() {
        title.clone()
    } else {
        format!("{title} · {}", page_label(issue))
    };
    format!(
        r#"<button class="binding" title="{tip}" aria-label="{select} {tip}" aria-pressed="{pressed}" style="--bg:{bg};--fg:{fg}{thickness}" data-url="{root}{}" data-meta="{}">
<span class="spine"><b>{}</b><span>{title}</span><i>&#10035;</i></span><span class="book-front"><img alt="" src="{root}{}" loading="{loading}" draggable="false"></span></button>"#,
        issue.dir(),
        metadata(issue),
        number(issue),
        jacket_name(e)
    )
}

fn shelf(lang: &str, issues: &[&Issued], root: &str) -> String {
    let first = issues[0];
    let bindings: String = issues
        .iter()
        .enumerate()
        .map(|(i, issue)| binding(root, issue, i))
        .collect();
    let title = label(lang, "The shelf", "La biblioteca");
    let hint = label(lang, "Pull out a spine", "Elegí un lomo");
    let grid = label(lang, "All issues", "Ver todos");
    let surprise = label(lang, "Surprise me", "Al azar");
    let prev = label(lang, "Previous issue", "Número anterior");
    let next = label(lang, "Next issue", "Número siguiente");
    let read = label(lang, "Read issue", "Leer número");
    format!(
        r##"<section class="library" hidden>
<header class="counter"><h1>{title}</h1><span>{hint}</span><div class="shelf-tools">
<a class="grid-jump" href="#issue-index">{GRIDICON} {grid}</a><button data-surprise>{DOTS} {surprise}</button></div></header>
<div class="case"><div class="bindings">{bindings}</div></div><div class="plank"></div>
<div class="shelf-label"><div class="browse"><button class="circ" data-advance="-1" aria-label="{prev}">{LEFT}</button><button class="circ" data-advance="1" aria-label="{next}">{RIGHT}</button></div>
<div class="shelf-pick" aria-live="polite" aria-atomic="true"><div class="pick-info"><div class="mono">{}</div><h2>{}</h2></div><a class="action" href="{root}{}">{read} {RIGHT}</a></div></div>
</section>"##,
        metadata(first),
        prose(&first.edition.title),
        first.dir()
    )
}

pub(super) fn archive(language: &str, issues: &[&Issued], other: Option<&str>) -> Page {
    let path = format!("{}archive/", prefix(language));
    let root = depth_root(&path);
    let name = &issues[0].edition.publication_name;
    let title = label(language, "All issues", "Todos los números");
    let count = issues.len();
    let stories: usize = issues.iter().map(|issue| issue.pieces.len()).sum();
    let noun = label(language, "issues", "números");
    let articles = label(language, "stories", "artículos");
    let body = format!(
        r#"{}<section class="section" id="issue-index" tabindex="-1" aria-labelledby="archive-title">
<div class="section-head"><h2 id="archive-title">{title}</h2><span class="mono">{count} {noun} &nbsp; / &nbsp; {stories} {articles}</span></div><div class="issues">{}</div></section>"#,
        shelf(language, issues, &root),
        grid(issues.iter().copied(), &root)
    );
    Page {
        path,
        language: language.to_string(),
        schema: serde_json::json!({"@type":"CollectionPage"}),
        title: format!("{title} · {name}"),
        description: format!(
            "{} {count} {noun} · {stories} {articles}.",
            label(
                language,
                "Browse the Berreta Futura archive of software engineering and AI writing.",
                "Explorá el archivo de Berreta Futura sobre ingeniería de software e IA."
            )
        ),
        image: None,
        alternate: other.map(|o| (o.to_string(), format!("{}archive/", prefix(o)))),
        layout: super::Layout::Archive,
        body,
    }
}
