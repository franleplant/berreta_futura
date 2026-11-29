use crate::capture;
use crate::model::kinds::PrintLayout;
use crate::util::{escape_html, parallel};
use anyhow::{Context, Result};
use ego_tree::NodeId;
use regex::Regex;
use scraper::{Html, Selector};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use url::Url;

static PDF_PAGE_COUNT: LazyLock<regex::bytes::Regex> =
    LazyLock::new(|| regex::bytes::Regex::new(r"/Count (\d+)").unwrap());
static IMG_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<img\b[^>]*>").unwrap());
static ANCHOR_HREF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)(<a\b[^>]*\bhref=["'])([^"'#][^"']*)(["'])"#).unwrap());
static SVG_BLOCK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<svg\b.*?</svg>").unwrap());
static OPEN_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<([a-zA-Z][a-zA-Z0-9]*)\b([^>]*)>").unwrap());
static H1_OPEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<h1[\s>]").unwrap());
static HTML_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static STYLE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<style\b[^>]*>.*?</style>").unwrap());
static TAG_ATTR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"([A-Za-z_:][-A-Za-z0-9_:.]*)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap()
});

const JUNK: &str = "script, noscript, iframe, video, audio, embed, object, form, button, input, \
select, textarea, canvas, dialog, template, .related-posts, .related-wrapper, .related, \
.navigation, .post-nav, .pagination, .comments, #comments, .comment-section, .share, .social, \
[class*=\"subscribe\"], [class*=\"newsletter\"], [id*=\"newsletter\"], a[href*=\"#/portal\"], .modal, .popup, .pswp, .post-footer, .sidebar, .search, .cookie-banner, \
.skip-link, .read-next, .site-header, .site-footer, .kg-video-card, .kg-embed-card, \
.kg-audio-card, .kg-file-card, .kg-signup-card, .kg-cta-card, [class*=\"bookmark\"]";
const CHROME: &str = "header, nav, footer, aside";
const CHROME_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(180);
const CAPS_MM: [u32; 3] = [130, 110, 90];
const CHROME_APPS: [&str; 4] = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
];
const KEEP_EMPTY: [&str; 12] = [
    "br", "wbr", "hr", "img", "svg", "picture", "table", "pre", "td", "th", "col", "colgroup",
];
const CONTENT_TAGS: [&str; 6] = ["img", "svg", "picture", "table", "pre", "hr"];
const ROOTS: [&str; 6] = [
    "main",
    "article",
    "[role=\"main\"]",
    "#content",
    ".post",
    ".entry-content",
];
const READER_CSS: &str = r"<style>
@page { {page} {pagebox} }
html { font-size: {font}pt; }
body { font-family: Georgia, 'Times New Roman', serif; line-height: 1.5; color: #111;
  background: #fff; {body} }
h1 { font-size: 1.9rem; line-height: 1.25; margin: 0 0 0.4em; {h1} }
h2 { font-size: 1.4rem; margin: 1.2em 0 0.4em; }
h3 { font-size: 1.2rem; margin: 1.1em 0 0.3em; }
h4, h5, h6 { font-size: 1.05rem; margin: 1em 0 0.3em; }
p, ul, ol, table { margin: 0.55em 0; }
li { margin: 0.2em 0; }
a { color: inherit; }
img { display: block; max-width: 100%; max-height: {cap}mm; width: auto; height: auto;
  margin: 0.9em auto; }
figure { margin: 0.9em auto; }
figcaption { font-size: 0.85rem; color: #555; text-align: center; margin-top: 0.35em; }
pre { font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 0.8rem;
  line-height: 1.4; background: #f5f5f5; border: 0.3mm solid #ddd; padding: 0.6em 0.8em;
  white-space: pre-wrap; word-break: break-word; margin: 0.8em 0; }
code { font-family: ui-monospace, Menlo, Consolas, monospace; font-size: 0.85em; }
blockquote { margin: 0.8em 0; padding-left: 1em; border-left: 0.8mm solid #bbb; color: #333; }
table { border-collapse: collapse; font-size: 0.85rem; }
td, th { border: 0.2mm solid #ccc; padding: 0.3em 0.5em; text-align: left; }
hr { border: 0; border-top: 0.3mm solid #ccc; margin: 1.2em 0; }
@media print {
  body { orphans: 3; widows: 3; }
  img, figure, table { break-inside: avoid; }
  h1, h2, h3, h4 { break-after: avoid; }
}
{counterstyles}
</style>";

#[derive(clap::Args)]
pub struct PrintArgs {
    pub url: String,
    #[arg(
        long,
        help = "Saved HTML to clean instead of fetching the URL (for pages curl cannot reach: login walls, JS-rendered apps)"
    )]
    pub html: Option<PathBuf>,
    #[arg(long, help = "Output directory (default: output/print/<slug>)")]
    pub out: Option<PathBuf>,
    #[arg(
        long,
        help = "Browser binary for the PDF step (default: first Chrome/Chromium found)"
    )]
    pub chrome: Option<PathBuf>,
    #[arg(
        long = "image-cap",
        help = "Fixed image height cap in mm (default: try 130, 110, 90 and keep the densest PDF)"
    )]
    pub image_cap: Option<u32>,
    #[arg(
        long,
        value_enum,
        default_value_t = PrintLayout::A5,
        help = "Page layout"
    )]
    pub layout: PrintLayout,
}

struct Layout {
    page: &'static str,
    font: &'static str,
    body: &'static str,
    h1: &'static str,
    pagebox: &'static str,
}

const FOOT: &str = "font-family: Georgia, serif; font-size: 8.5pt; color: #666;";

fn counter_styles() -> String {
    let syms = |start: u32| -> String {
        (0..300)
            .map(|i| format!("\"{}\" ", start + 2 * i))
            .collect()
    };
    format!(
        "@counter-style pageleft {{ system: fixed; symbols: {}; }}\n\
@counter-style pageright {{ system: fixed; symbols: {}; }}",
        syms(1),
        syms(2)
    )
}

fn layout(name: PrintLayout) -> &'static Layout {
    match name {
        PrintLayout::Single => &Layout {
            page: "size: A4; margin: 18mm;",
            font: "11",
            body: "max-width: 150mm; margin: 0 auto;",
            h1: "",
            pagebox: "@bottom-center { content: counter(page); {foot} }",
        },
        PrintLayout::Columns => &Layout {
            page: "size: A4; margin: 14mm 12mm;",
            font: "9.5",
            body: "columns: 2; column-gap: 8mm;",
            h1: "column-span: all;",
            pagebox: "@bottom-center { content: counter(page); {foot} }",
        },
        PrintLayout::A5 => &Layout {
            page: "size: A4 landscape; margin: 12mm 11mm;",
            font: "9.5",
            body: "columns: 2; column-gap: 22mm;",
            h1: "",
            pagebox: "@bottom-left { content: counter(page, pageleft); {foot} } \
@bottom-right { content: counter(page, pageright); {foot} }",
        },
    }
}

pub fn run(args: &PrintArgs) -> Result<i32> {
    let lay = layout(args.layout);
    let base = Url::parse(&args.url).context("parsing url")?;
    let raw = match &args.html {
        Some(p) => capture::decode_page(
            &fs::read(p).with_context(|| format!("reading {}", p.display()))?,
            "",
        )?,
        None => capture::curl_text(&args.url)?,
    };
    let title = capture::page_title(&raw).unwrap_or_else(|| "untitled".to_string());
    let out_dir = args
        .out
        .clone()
        .unwrap_or_else(|| Path::new("output/print").join(capture::source_id(&title, &args.url)));
    fs::create_dir_all(&out_dir)?;
    let mut doc = Html::parse_document(&raw);
    clean(&mut doc);
    strip_link_litter(&mut doc);
    strip_empty(&mut doc);
    strip_dangling_tails(&mut doc);
    strip_empty(&mut doc);
    let page = reader_content(&doc);
    let (page, images) = localize_images(&page, &base, &out_dir)?;
    let pdf = out_dir.join("print.pdf");
    let chrome = chrome_binary(args.chrome.as_deref())?;
    let caps = args.image_cap.map_or_else(|| CAPS_MM.to_vec(), |c| vec![c]);
    let (cap, pages) = render_densest(&chrome, &out_dir, (&page, &base, &title, lay), &caps)?;
    println!(
        "printable: {} ({pages} pages, images fit to {cap}mm, {images} images localized)",
        pdf.display()
    );
    println!("next: open {} and print it", pdf.display());
    Ok(0)
}

fn render_densest(
    chrome: &Path,
    out_dir: &Path,
    (page, base, title, lay): (&str, &Url, &str, &Layout),
    caps: &[u32],
) -> Result<(u32, usize)> {
    let index = out_dir.join("index.html");
    let pdf = out_dir.join("print.pdf");
    if let [cap] = caps {
        fs::write(&index, finish(page, base, title, *cap, lay))?;
        print_pdf(chrome, &index, &pdf)?;
        return Ok((*cap, pdf_pages(&pdf)?));
    }
    let trials = parallel(caps, |&cap| {
        let trial_html = out_dir.join(format!("trial-{cap}.html"));
        let trial_pdf = out_dir.join(format!("trial-{cap}.pdf"));
        fs::write(&trial_html, finish(page, base, title, cap, lay))?;
        print_pdf(chrome, &trial_html, &trial_pdf)?;
        let pages = pdf_pages(&trial_pdf)?;
        Ok((cap, pages, trial_html, trial_pdf))
    })
    .into_iter()
    .collect::<Result<Vec<_>>>()?;
    let mut winner_idx = 0;
    for (idx, (_, pages, _, _)) in trials.iter().enumerate().skip(1) {
        if *pages < trials[winner_idx].1 {
            winner_idx = idx;
        }
    }
    let (cap, pages, win_html, win_pdf) = &trials[winner_idx];
    fs::rename(win_html, &index)?;
    fs::rename(win_pdf, &pdf)?;
    for (idx, (_, _, h, p)) in trials.iter().enumerate() {
        if idx != winner_idx {
            let _ = fs::remove_file(h);
            let _ = fs::remove_file(p);
        }
    }
    Ok((*cap, *pages))
}

fn pdf_pages(pdf: &Path) -> Result<usize> {
    max_count(&fs::read(pdf)?)
        .ok_or_else(|| anyhow::anyhow!("no page count found in {}", pdf.display()))
}

fn max_count(bytes: &[u8]) -> Option<usize> {
    PDF_PAGE_COUNT
        .captures_iter(bytes)
        .filter_map(|c| std::str::from_utf8(&c[1]).ok().and_then(|n| n.parse().ok()))
        .max()
}

fn chrome_binary(flag: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = flag {
        anyhow::ensure!(p.exists(), "--chrome {} does not exist", p.display());
        return Ok(p.to_path_buf());
    }
    if let Some(p) = CHROME_APPS.iter().map(Path::new).find(|p| p.exists()) {
        return Ok(p.to_path_buf());
    }
    for name in ["google-chrome", "chromium", "chromium-browser"] {
        let out = std::process::Command::new("which").arg(name).output();
        if let Ok(o) = out {
            if o.status.success() {
                return Ok(PathBuf::from(
                    String::from_utf8_lossy(&o.stdout).trim().to_string(),
                ));
            }
        }
    }
    anyhow::bail!("no Chrome or Chromium found for PDF output; pass --chrome <browser binary>")
}

fn file_url(path: &Path) -> Result<String> {
    url::Url::from_file_path(path)
        .map(String::from)
        .map_err(|()| anyhow::anyhow!("{} is not an absolute file path", path.display()))
}

fn print_pdf(chrome: &Path, index: &Path, pdf: &Path) -> Result<()> {
    let mut cmd = std::process::Command::new(chrome);
    cmd.args(["--headless=new", "--disable-gpu", "--no-pdf-header-footer"])
        .arg(format!("--print-to-pdf={}", pdf.display()))
        .arg(file_url(&index.canonicalize()?)?);
    let (status, err) = crate::caller::run_with_timeout(cmd, CHROME_TIMEOUT)
        .context("chrome pdf print did not finish")?;
    if !status.success() || !pdf.exists() {
        let err = String::from_utf8_lossy(&err);
        anyhow::bail!(
            "chrome pdf print failed: {}",
            err.lines().last().unwrap_or("")
        );
    }
    Ok(())
}

fn strip_link_litter(doc: &mut Html) {
    let ids: Vec<NodeId> = doc
        .select(&sel("p, li"))
        .filter(is_link_litter)
        .map(|e| e.id())
        .collect();
    for id in ids {
        if let Some(mut n) = doc.tree.get_mut(id) {
            n.detach();
        }
    }
}

fn is_link_litter(e: &scraper::ElementRef) -> bool {
    let anchors: Vec<String> = e
        .select(&sel("a"))
        .map(|a| a.text().collect::<String>().trim().to_string())
        .collect();
    let url_like = |t: &String| t.starts_with("http") || t.starts_with("www.");
    if anchors.is_empty() || !anchors.iter().all(url_like) {
        return false;
    }
    let total = e.text().flat_map(str::split_whitespace).count();
    let linked: usize = anchors.iter().map(|t| t.split_whitespace().count()).sum();
    total.saturating_sub(linked) <= 2
}

fn sel(s: &str) -> Selector {
    Selector::parse(s).unwrap()
}

fn clean(doc: &mut Html) {
    let mut ids: Vec<NodeId> = doc.select(&sel(JUNK)).map(|e| e.id()).collect();
    let (root, is_body) = content_root(doc);
    ids.extend(
        doc.select(&sel(CHROME))
            .filter(|e| !related(doc, e.id(), root))
            .map(|e| e.id()),
    );
    if is_body {
        let direct = "body > header, body > nav, body > footer, body > aside";
        ids.extend(doc.select(&sel(direct)).map(|e| e.id()));
    }
    for id in ids {
        if let Some(mut n) = doc.tree.get_mut(id) {
            n.detach();
        }
    }
}

fn strip_empty(doc: &mut Html) {
    let ids: Vec<NodeId> = doc
        .select(&sel("body *"))
        .filter(|e| is_empty(e))
        .map(|e| e.id())
        .collect();
    for id in ids {
        if let Some(mut n) = doc.tree.get_mut(id) {
            n.detach();
        }
    }
}

fn is_empty(e: &scraper::ElementRef) -> bool {
    !KEEP_EMPTY.contains(&e.value().name())
        && !e.text().any(|t| !t.trim().is_empty())
        && !has_content(e)
}

fn has_content(e: &scraper::ElementRef) -> bool {
    e.descendants()
        .filter_map(scraper::ElementRef::wrap)
        .any(|d| CONTENT_TAGS.contains(&d.value().name()))
}

fn strip_dangling_tails(doc: &mut Html) {
    loop {
        let ids: Vec<NodeId> = doc
            .select(&sel("p"))
            .filter(is_dangling_tail)
            .map(|e| e.id())
            .collect();
        if ids.is_empty() {
            return;
        }
        for id in ids {
            if let Some(mut n) = doc.tree.get_mut(id) {
                n.detach();
            }
        }
    }
}

fn is_dangling_tail(e: &scraper::ElementRef) -> bool {
    if has_content(e) || e.next_siblings().any(|n| n.value().is_element()) {
        return false;
    }
    let text = e.text().collect::<String>().trim().to_string();
    text.ends_with(':') || text.chars().filter(|c| c.is_alphanumeric()).count() <= 3
}

fn content_root(doc: &Html) -> (NodeId, bool) {
    for s in ROOTS {
        if let Some(e) = doc.select(&sel(s)).next() {
            return (e.id(), false);
        }
    }
    let body = doc
        .select(&sel("body"))
        .next()
        .map_or_else(|| doc.root_element().id(), |e| e.id());
    (body, true)
}

fn related(doc: &Html, a: NodeId, b: NodeId) -> bool {
    let chain = |id: NodeId| {
        doc.tree
            .get(id)
            .into_iter()
            .flat_map(move |n| std::iter::once(id).chain(n.ancestors().map(|x| x.id())))
    };
    chain(a).any(|x| x == b) || chain(b).any(|x| x == a)
}

fn attr(tag: &str, name: &str) -> Option<String> {
    TAG_ATTR.captures_iter(tag).find_map(|c| {
        c[1].eq_ignore_ascii_case(name).then(|| {
            c.get(2)
                .or_else(|| c.get(3))
                .map_or("", |m| m.as_str())
                .to_string()
        })
    })
}

fn img_source(tag: &str, base: &Url) -> Option<String> {
    let raw = attr(tag, "src")
        .filter(|s| !s.is_empty())
        .or_else(|| attr(tag, "data-src"))
        .or_else(|| {
            attr(tag, "srcset")
                .or_else(|| attr(tag, "data-srcset"))
                .and_then(|s| largest_srcset(&s))
        })?;
    base.join(raw.trim()).ok().map(String::from)
}

fn largest_srcset(srcset: &str) -> Option<String> {
    srcset
        .split(',')
        .filter_map(|c| {
            let mut it = c.split_whitespace();
            let u = it.next()?;
            let w = it
                .next()
                .and_then(|d| d.trim_end_matches(['w', 'x']).parse::<f64>().ok())
                .unwrap_or(1.0);
            Some((u.to_string(), w))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(u, _)| u)
}

fn rebuild_img(tag: &str, src: &str) -> String {
    let mut out = format!("<img src=\"{}\"", escape_html(src));
    for k in ["alt", "width", "height"] {
        if let Some(v) = attr(tag, k) {
            out += &format!(" {k}=\"{}\"", escape_html(&v));
        }
    }
    out + ">"
}

fn localize_images(html: &str, base: &Url, dir: &Path) -> Result<(String, usize)> {
    let mut urls: Vec<String> = Vec::new();
    for m in IMG_TAG.find_iter(html) {
        if attr(m.as_str(), "src").is_some_and(|s| s.starts_with("data:")) {
            continue;
        }
        if let Some(u) = img_source(m.as_str(), base) {
            if u.starts_with("http") && !urls.contains(&u) {
                urls.push(u);
            }
        }
    }
    let assets = dir.join("assets");
    fs::create_dir_all(&assets)?;
    let local = download_all(&urls, &assets);
    let out = IMG_TAG.replace_all(html, |c: &regex::Captures| {
        let tag = c.get(0).unwrap().as_str();
        if attr(tag, "src").is_some_and(|s| s.starts_with("data:")) {
            return tag.to_string();
        }
        match img_source(tag, base).and_then(|u| local.get(&u)) {
            Some(l) => rebuild_img(tag, l),
            None => String::new(),
        }
    });
    Ok((out.into_owned(), local.len()))
}

fn download_all(urls: &[String], assets: &Path) -> HashMap<String, String> {
    let indexed: Vec<(usize, &String)> = urls.iter().enumerate().collect();
    let results = parallel(&indexed, |(i, u)| {
        capture::curl_image(u, &assets.join(format!("{:03}", i + 1)))
    });
    let mut map = HashMap::new();
    for (u, r) in urls.iter().zip(results) {
        match r {
            Ok(p) => {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                map.insert(u.clone(), format!("assets/{name}"));
            }
            Err(e) => eprintln!("warning: dropping image {u}: {e:#}"),
        }
    }
    map
}

fn absolutize_hrefs(html: &str, base: &Url) -> String {
    ANCHOR_HREF
        .replace_all(html, |c: &regex::Captures| {
            base.join(&c[2])
                .map_or_else(|_| c[0].to_string(), |u| format!("{}{}{}", &c[1], u, &c[3]))
        })
        .into_owned()
}

fn reader_content(doc: &Html) -> String {
    let (root, is_body) = content_root(doc);
    let el = doc
        .tree
        .get(root)
        .and_then(scraper::ElementRef::wrap)
        .unwrap_or_else(|| doc.root_element());
    if is_body {
        el.inner_html()
    } else {
        el.html()
    }
}

fn strip_attrs(html: &str) -> String {
    let mut svgs: Vec<String> = Vec::new();
    let stashed = SVG_BLOCK.replace_all(html, |c: &regex::Captures| {
        svgs.push(c[0].to_string());
        format!("\u{1}{}\u{1}", svgs.len() - 1)
    });
    let mut out = OPEN_TAG
        .replace_all(&stashed, |c: &regex::Captures| {
            let name = c[1].to_lowercase();
            let keep: &[&str] = match name.as_str() {
                "a" => &["href"],
                "img" => &["src", "alt", "width", "height"],
                "td" | "th" => &["colspan", "rowspan"],
                _ => &[],
            };
            let mut t = format!("<{name}");
            for k in keep {
                if let Some(v) = attr(&c[0], k) {
                    t += &format!(" {k}=\"{v}\"");
                }
            }
            t + ">"
        })
        .into_owned();
    for (i, svg) in svgs.iter().enumerate() {
        out = out.replace(&format!("\u{1}{i}\u{1}"), svg);
    }
    out
}

fn ensure_h1(html: &str, title: &str) -> String {
    if H1_OPEN.is_match(html) {
        html.to_string()
    } else {
        format!("<h1>{}</h1>\n{html}", escape_html(title))
    }
}

fn finish(html: &str, base: &Url, title: &str, cap: u32, lay: &Layout) -> String {
    let s = HTML_COMMENT.replace_all(html, " ").into_owned();
    let s = STYLE_BLOCK.replace_all(&s, " ").into_owned();
    let s = strip_attrs(&s);
    let s = absolutize_hrefs(&s, base);
    let s = ensure_h1(&s, title);
    let css = READER_CSS
        .replace("{pagebox}", &lay.pagebox.replace("{foot}", FOOT))
        .replace("{counterstyles}", &counter_styles())
        .replace("{page}", lay.page)
        .replace("{font}", lay.font)
        .replace("{body}", lay.body)
        .replace("{h1}", lay.h1)
        .replace("{cap}", &cap.to_string());
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n\
{css}\n</head>\n<body>\n{s}\n</body>\n</html>\n",
        escape_html(title)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_with_spaces_and_hashes_becomes_a_percent_encoded_file_url() {
        let url = file_url(Path::new("/tmp/my print/a#b?.html")).expect("absolute");
        assert_eq!(url, "file:///tmp/my%20print/a%23b%3F.html");
        assert!(file_url(Path::new("relative.html")).is_err());
    }

    #[test]
    fn clean_strips_chrome_and_keeps_article() {
        let html = "<html><head><title>t</title></head><body><header id=\"site\">chrome</header>\
<nav>menu</nav><article><header><h1>Post</h1></header><p>body</p><script>x()</script>\
<div class=\"related-posts\">more</div></article><footer>foot</footer></body></html>";
        let mut doc = Html::parse_document(html);
        clean(&mut doc);
        let out = doc.root_element().html();
        assert!(out.contains("<h1>Post</h1>"));
        assert!(out.contains("<p>body</p>"));
        for gone in ["chrome", "menu", "more", "foot", "x()"] {
            assert!(!out.contains(gone), "still contains {gone}");
        }
    }

    #[test]
    fn clean_without_content_root_strips_direct_chrome() {
        let html = "<html><body><header>chrome</header><div><h1>Post</h1><p>body</p></div>\
<footer>foot</footer></body></html>";
        let mut doc = Html::parse_document(html);
        clean(&mut doc);
        let out = doc.root_element().html();
        assert!(out.contains("<p>body</p>"));
        assert!(!out.contains("chrome"));
        assert!(!out.contains("foot"));
    }

    #[test]
    fn link_litter_goes_prose_links_stay() {
        let html = "<html><body><article><p>The code is at <a href=\"https://g.com/r\">\
https://g.com/r</a>.</p><p>pinned: <a href=\"https://x.com/a/1\">https://x.com/a/1</a></p>\
<ul><li>X - <a href=\"https://x.com/a\">https://x.com/a</a></li></ul>\
<figure class=\"kg-bookmark-card\"><a href=\"/other\">Other post</a></figure>\
</article></body></html>";
        let mut doc = Html::parse_document(html);
        clean(&mut doc);
        strip_link_litter(&mut doc);
        strip_empty(&mut doc);
        let out = doc.root_element().html();
        assert!(out.contains("The code is at"));
        assert!(!out.contains("pinned:"));
        assert!(!out.contains("<ul>"));
        assert!(!out.contains("Other post"));
    }

    #[test]
    fn page_count_is_the_max_pdf_count() {
        assert_eq!(max_count(b"<</Type/Pages/Count 3>> /Count 16 x"), Some(16));
        assert_eq!(max_count(b"no counts"), None);
    }

    #[test]
    fn layouts_resolve_and_unknown_fails() {
        let base = Url::parse("https://x.com/").unwrap();
        let two = finish("<p>x</p>", &base, "T", 110, layout(PrintLayout::Columns));
        assert!(two.contains("columns: 2;"));
        assert!(two.contains("column-span: all;"));
        let five = finish("<p>x</p>", &base, "T", 110, layout(PrintLayout::A5));
        assert!(five.contains("size: A4 landscape;"));
        assert!(five.contains("column-gap: 22mm;"));
        assert!(five.contains("counter(page, pageleft)"));
        assert!(five.contains("@counter-style pageright { system: fixed; symbols: \"2\" \"4\""));
        assert!(PrintLayout::parse("booklet").is_err());
    }

    #[test]
    fn finish_builds_a_reader_page() {
        let base = Url::parse("https://x.com/").unwrap();
        let out = finish(
            "<p>x</p>",
            &base,
            "T & Co",
            110,
            layout(PrintLayout::Single),
        );
        assert!(out.contains("max-height: 110mm"));
        assert!(out.contains("@bottom-center { content: counter(page);"));
        assert!(!out.contains("{cap}"));
        assert!(out.contains("<title>T &amp; Co</title>"));
        assert!(out.contains("<h1>T &amp; Co</h1>"));
        assert!(out.contains("Georgia"));
    }

    #[test]
    fn attrs_are_stripped_to_reader_whitelist() {
        let html = "<div class=\"x\" style=\"c:red\"><a href=\"/a\" target=\"_b\">l</a>\
<img src=\"s\" alt=\"a\" class=\"k\"><svg viewBox=\"0 0 1 1\"><path d=\"M0\"/></svg></div>";
        let out = strip_attrs(html);
        assert!(out.contains("<div><a href=\"/a\">l</a><img src=\"s\" alt=\"a\">"));
        assert!(out.contains("viewBox=\"0 0 1 1\""));
        assert!(out.contains("<path d=\"M0\"/>"));
    }

    #[test]
    fn dangling_tail_labels_are_dropped() {
        let html = "<html><body><article><p>Cya soon.</p><p>ps..</p><p>pps. socials:</p>\
</article></body></html>";
        let mut doc = Html::parse_document(html);
        strip_dangling_tails(&mut doc);
        let out = doc.root_element().html();
        assert!(out.contains("Cya soon."));
        assert!(!out.contains("ps.."));
        assert!(!out.contains("socials"));
    }

    #[test]
    fn strip_empty_drops_spacers_and_keeps_structure() {
        let html = "<html><body><article><p>text<br>more</p>\
<figure class=\"u-placeholder\"><div></div></figure><picture><source srcset=\"x 1w\">\
<img src=\"y\"></picture><table><tr><td></td><td>v</td></tr></table></article></body></html>";
        let mut doc = Html::parse_document(html);
        strip_empty(&mut doc);
        let out = doc.root_element().html();
        assert!(out.contains("text<br>more"));
        assert!(!out.contains("u-placeholder"));
        assert!(!out.contains("<source"));
        assert!(out.contains("<img src=\"y\">"));
        assert!(out.contains("<td></td><td>v</td>"));
    }

    #[test]
    fn largest_srcset_picks_widest() {
        let s = "https://x/a.png 600w, https://x/b.png 1200w, https://x/c.png 900w";
        assert_eq!(largest_srcset(s).unwrap(), "https://x/b.png");
    }

    #[test]
    fn rebuild_img_keeps_content_attrs_only() {
        let tag = "<img src=\"x\" class=\"kg-image\" alt=\"a\" loading=\"lazy\" \
onerror=\"hide()\" srcset=\"y 2x\">";
        let out = rebuild_img(tag, "assets/001.png");
        assert_eq!(out, "<img src=\"assets/001.png\" alt=\"a\">");
    }

    #[test]
    fn hrefs_become_absolute_but_anchors_stay() {
        let base = Url::parse("https://x.com/rad/").unwrap();
        let html = "<a href=\"/other/\">o</a><a href=\"#top\">t</a>";
        let out = absolutize_hrefs(html, &base);
        assert!(out.contains("href=\"https://x.com/other/\""));
        assert!(out.contains("href=\"#top\""));
    }
}
