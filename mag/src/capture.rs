use crate::caller::{self, write_atomic, Caller, ModelSpec};
use crate::model::shared::read_spec;
use crate::model::spec::SourceRecord;
use crate::pdf_text;
use anyhow::{anyhow, bail, Context, Result};
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

static CHARSET_DECL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)charset\s*=\s*[\x22']?([\w.:-]+)").unwrap());
static META_CHARSET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<meta[^>]+charset\s*=\s*[\x22']?\s*([\w.:-]+)").unwrap());
static HTML_ENTITY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&(?:#(x?)([0-9a-fA-F]+)|([a-zA-Z0-9]+));").unwrap());
static SR_ONLY_SPAN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<span\b[^>]*class="[^"]*\bsr-only\b[^"]*"[^>]*>.*?</span>"#).unwrap()
});
static MATH_ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<math\b([^>]*)>(.*?)</math>").unwrap());
static MATH_ALTTEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"\balttext="([^"]*)""#).unwrap());
static TEX_ANNOTATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<annotation\b[^>]*encoding="application/x-tex"[^>]*>(.*?)</annotation>"#)
        .unwrap()
});
static KATEX_HTML: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<span\b[^>]*class="katex-html""#).unwrap());
static LATEX_NOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<span\b[^>]*class="ltx_note ltx_role_footnote""#).unwrap());
static LATEX_NOTE_MARK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<sup\b[^>]*class="ltx_note_mark"[^>]*>.*?</sup>|<span\b[^>]*class="ltx_tag ltx_tag_note"[^>]*>.*?</span>"#)
        .unwrap()
});
static FOOTNOTE_REF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r##"(?is)<sup\b[^>]*>\s*<a\b[^>]*href="#fn[^"]*"[^>]*>[^<]*</a>\s*</sup>"##).unwrap()
});
static PLAIN_BREAK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n[ \t]*\n").unwrap());
static TEMPLATE_SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<script\b[^>]*\btype=["']text/template["'][^>]*>(.*?)</script>"#).unwrap()
});
static LATEX_BIBLIOGRAPHY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<section\b[^>]*class="[^"]*\bltx_bibliography\b[^"]*"[^>]*>.*?</section>"#)
        .unwrap()
});
static HTML_TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)<(?:[^>"']|"[^"]*"|'[^']*')*>"#).unwrap());
static HTML_COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static FIGCAPTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<figcaption\b[^>]*>.*?</figcaption>").unwrap());
static DATA_URI_SRC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)\bsrc="data:[^"]*""#).unwrap());
static SRC_ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bsrc="([^"]*)""#).unwrap());
static SUP_SUB_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?(?:sup|sub)>").unwrap());
static ATTR_QUOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<[a-z][\w-]*\b[^>]*\squote="[^"]+"[^>]*>"#).unwrap());
static SUP_NUMBER_REF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<a\b[^>]*>\s*<sup>\s*\d+\s*</sup>\s*</a>|<sup>\s*\d+\s*</sup>").unwrap()
});
static CARET_NOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\^\d+:?").unwrap());
static INLINE_NOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<d-footnote\b[^>]*>(.*?)</d-footnote>").unwrap());
static PRE_WRAP_DIV: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<div\b[^>]*class="[^"]*\bwhitespace-pre-wrap\b[^"]*"[^>]*>([^<]*)</div>"#)
        .unwrap()
});
static CAMEL_HUMP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([a-z])([A-Z])").unwrap());
static FIGURE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<figure\b.*?</figure>").unwrap());
static BLANK_LINE_RUN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n{3,}").unwrap());
static PRE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<pre\b[^>]*>(.*?)</pre>").unwrap());
static PRE_BUTTON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<button\b[^>]*>.*?</button>|<div\b[^>]*\bclass="ln"[^>]*>\s*\d*\s*</div>"#)
        .unwrap()
});
static PRE_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)<div\b[^>]*\bclass="(?:ec-)?line"[^>]*>"#).unwrap());
static LANGUAGE_CLASS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:language|lang|highlight-source|highlight)-([\w+#.-]+)$").unwrap()
});
static BARE_LANGUAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][\w+#.-]*$").unwrap());
static TITLE_ELEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
static X_POST_TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^.+ X: "(.+)" / X$"#).unwrap());
static TITLE_SEPARATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+[|\u{2022}\u{00b7}]\s+").unwrap());
static LD_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#""(?:author|publisher)"\s*:\s*\[?\s*\{[^{}]*?"name"\s*:\s*"([^"]+)""#).unwrap()
});
static DATETIME_ATTR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"datetime=["'](\d{4}-\d{2}-\d{2})"#).unwrap());
static NUMBERED_ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+\.\s").unwrap());
static CODE_FENCE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)```[^\n]*\n(.*?)```").unwrap());
static MD_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(`[^`\n]*`)|\[([^\]]*)\]\((?:[^()\s]|\([^()\s]*\))*\)").unwrap());
static MD_IMAGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[([^\]]*)\]\([^)]*\)").unwrap());
static REMOTE_MD_IMAGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!\[[^\]]*\]\(((?:https?|file)://[^)\s]+)\)").unwrap());
static MD_IMAGE_TARGET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!\[[^\]]*\]\(([^)]+)\)").unwrap());

const RAW_DIR: &str = ".magazine/capture";
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36";

const SHINGLE_WORDS: usize = 12;
const MISS_RATE_LIMIT: f64 = 0.02;
const CODE_EDGE_CHARS: usize = 40;
const ORDER_TOLERANCE: usize = 0;
const GAP_WORD_LIMIT: usize = 200;
const EDGE_WORD_LIMIT: usize = 120;
const EDGE_PARAGRAPH_WORDS: usize = 30;
const CHROME_MARKERS: [&str; 10] = [
    "author",
    "authors",
    "bio",
    "comment",
    "comments",
    "disclaimer",
    "discussion",
    "newsletter",
    "related",
    "share",
];
const DISCLAIMER_PHRASE: &str = "informational purposes only";
const EDGE_WINDOW_WORDS: usize = 8;

pub fn source_id(title: &str, url: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = true;
    for c in title.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    let slug: String = slug.trim_matches('-').chars().take(48).collect();
    let slug = slug.trim_end_matches('-');
    let hash = crate::util::sha256_hex(url.as_bytes());
    format!("{slug}-{}", &hash[..8])
}

pub(crate) fn curl_text(url: &str) -> Result<String> {
    let fetch = |extra: &[&str]| {
        Command::new("curl")
            .args([
                "-sL",
                "--compressed",
                "--max-time",
                "90",
                "-A",
                USER_AGENT,
                "--fail",
            ])
            .args(["-w", "\n%{content_type}"])
            .args(extra)
            .arg(url)
            .output()
            .context("spawning curl")
    };
    let mut out = fetch(&[])?;
    if !out.status.success() {
        out = fetch(&["--http1.1"])?;
    }
    if !out.status.success() {
        bail!(
            "fetching {url} failed (curl exit {})",
            out.status.code().unwrap_or(-1)
        );
    }
    let split = out.stdout.iter().rposition(|b| *b == b'\n').unwrap_or(0);
    let (body, content_type) = out.stdout.split_at(split);
    let content_type = String::from_utf8_lossy(content_type);
    let page = decode_page(body, &content_type)?;
    let kind = content_type.trim();
    Ok(match () {
        () if kind.starts_with("text/plain") => plain_as_html(&page),
        () if kind.starts_with("text/markdown") => markdown_as_html(&page),
        () => page,
    })
}

fn markdown_as_html(text: &str) -> String {
    let title = text
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .unwrap_or("")
        .trim()
        .replace('&', "&amp;")
        .replace('<', "&lt;");
    let mut body = String::new();
    pulldown_cmark::html::push_html(
        &mut body,
        pulldown_cmark::Parser::new_ext(text, pulldown_cmark::Options::ENABLE_TABLES),
    );
    format!("<html><head><title>{title}</title></head><body><main>\n{body}</main></body></html>")
}

fn plain_as_html(text: &str) -> String {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\r', "");
    let title = escaped
        .lines()
        .find(|l| l.chars().any(char::is_alphanumeric))
        .unwrap_or("")
        .trim();
    let blocks: String = PLAIN_BREAK
        .split(&escaped)
        .filter(|b| !b.trim().is_empty())
        .map(|b| format!("<p>{}</p>\n", b.trim_end()))
        .collect();
    format!("<html><head><title>{title}</title></head><body><main>\n{blocks}</main></body></html>")
}

fn declared_charset(body: &[u8], content_type: &str) -> Option<String> {
    let head = String::from_utf8_lossy(&body[..body.len().min(4096)]).into_owned();
    CHARSET_DECL
        .captures(content_type)
        .or_else(|| META_CHARSET.captures(&head))
        .map(|c| c[1].to_string())
}

pub fn decode_page(body: &[u8], content_type: &str) -> Result<String> {
    let Some(label) = declared_charset(body, content_type) else {
        return Ok(match encoding_rs::Encoding::for_bom(body) {
            Some((encoding, _)) => encoding.decode(body).0.into_owned(),
            None => String::from_utf8_lossy(body).into_owned(),
        });
    };
    let encoding = encoding_rs::Encoding::for_label(label.as_bytes())
        .with_context(|| format!("the page declares the unknown charset {label:?}"))?;
    Ok(encoding.decode(body).0.into_owned())
}

pub(crate) fn curl_image(url: &str, dest_stem: &Path) -> Result<PathBuf> {
    let tmp = dest_stem.with_extension("tmp");
    let out = Command::new("curl")
        .args(["-sL", "--max-time", "120", "--retry", "3"])
        .arg("--retry-all-errors")
        .args(["-A", USER_AGENT, "--fail", "-o"])
        .arg(&tmp)
        .args(["-w", "%{content_type}", url])
        .output()
        .context("spawning curl")?;
    if !out.status.success() {
        let _ = fs::remove_file(&tmp);
        bail!(
            "downloading image {url} failed (curl exit {})",
            out.status.code().unwrap_or(-1)
        );
    }
    let ctype = String::from_utf8_lossy(&out.stdout).to_lowercase();
    let ext = match (
        sniff_image(&fs::read(&tmp)?),
        ctype.split(';').next().unwrap_or("").trim(),
    ) {
        (Some(ext), _) => ext,
        (None, "image/png") => "png",
        (None, "image/jpeg" | "image/jpg") => "jpg",
        (None, "image/gif") => "gif",
        (None, "image/webp") => "webp",
        (None, "image/svg+xml") => "svg",
        (None, "image/avif") => "avif",
        (None, other) => {
            let _ = fs::remove_file(&tmp);
            bail!("image {url} came back as '{other}', not an image");
        }
    };
    if ext == "avif" {
        let dest = dest_stem.with_extension("png");
        transcode_avif(&tmp, &dest, url)?;
        let _ = fs::remove_file(&tmp);
        return Ok(dest);
    }
    if ext == "webp" || ext == "gif" || ext == "svg" {
        let dest = dest_stem.with_extension("png");
        let bytes = fs::read(&tmp)?;
        let png = if ext == "svg" {
            svg_to_png(&bytes)
        } else {
            to_png(&bytes)
        }
        .with_context(|| format!("decoding {url}"))?;
        fs::write(&dest, png).with_context(|| format!("writing {}", dest.display()))?;
        fs::remove_file(&tmp)?;
        return Ok(dest);
    }
    let dest = dest_stem.with_extension(ext);
    fs::rename(&tmp, &dest).with_context(|| format!("writing {}", dest.display()))?;
    Ok(dest)
}

fn transcode_avif(src: &Path, dest: &Path, url: &str) -> Result<()> {
    let sips = Command::new("sips")
        .args(["-s", "format", "png"])
        .arg(src)
        .arg("--out")
        .arg(dest)
        .output();
    if sips.is_ok_and(|o| o.status.success()) && dest.is_file() {
        return Ok(());
    }
    let ffmpeg = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(src)
        .arg(dest)
        .output();
    if ffmpeg.is_ok_and(|o| o.status.success()) && dest.is_file() {
        return Ok(());
    }
    let _ = fs::remove_file(src);
    bail!(
        "image {url} is AVIF and could not be converted to PNG (neither sips nor ffmpeg succeeded)"
    )
}

fn sniff_image(bytes: &[u8]) -> Option<&'static str> {
    let head = &bytes[..bytes.len().min(16)];
    match head {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        [_, _, _, _, b'f', b't', b'y', b'p', b'a', b'v', b'i', b'f', ..] => Some("avif"),
        _ => None,
    }
}

fn to_png(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    image::load_from_memory(bytes)?
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)?;
    Ok(out)
}

static SVG_FONTS: LazyLock<std::sync::Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
    let mut db = usvg::fontdb::Database::new();
    db.load_fonts_dir(crate::util::assets_dir().join("fonts"));
    db.load_system_fonts();
    std::sync::Arc::new(db)
});

const MAX_SVG_SIDE: f32 = 4096.0;

pub(crate) fn svg_to_png(bytes: &[u8]) -> Result<Vec<u8>> {
    let options = usvg::Options {
        fontdb: std::sync::Arc::clone(&SVG_FONTS),
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_data(bytes, &options)?;
    let size = tree.size();
    if size.width() <= 0.0 || size.height() <= 0.0 {
        bail!("the SVG has no drawable size");
    }
    let wanted = (2400.0 / size.width()).max(1.0);
    let max_scale = (MAX_SVG_SIDE / size.width()).min(MAX_SVG_SIDE / size.height());
    let scale = wanted.min(max_scale);
    let width = (size.width() * scale).ceil().max(1.0) as u32;
    let height = (size.height() * scale).ceil().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| anyhow!("the SVG has no drawable size"))?;
    pixmap.fill(tiny_skia::Color::WHITE);
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap.encode_png()?)
}

fn named_entity(name: &str) -> Option<&'static str> {
    match name {
        "amp" => Some("&"),
        "lt" => Some("<"),
        "gt" => Some(">"),
        "quot" => Some("\""),
        "apos" => Some("'"),
        "nbsp" => Some(" "),
        "rsquo" => Some("\u{2019}"),
        "lsquo" => Some("\u{2018}"),
        "rdquo" => Some("\u{201d}"),
        "ldquo" => Some("\u{201c}"),
        "hellip" => Some("\u{2026}"),
        "mdash" => Some("\u{2014}"),
        "ndash" => Some("\u{2013}"),
        _ => None,
    }
}

pub fn decode_entities(s: &str) -> String {
    HTML_ENTITY
        .replace_all(s, |c: &regex::Captures| {
            if let Some(digits) = c.get(2) {
                let radix = if c.get(1).is_some_and(|m| !m.is_empty()) {
                    16
                } else {
                    10
                };
                return u32::from_str_radix(digits.as_str(), radix)
                    .ok()
                    .and_then(char::from_u32)
                    .map_or_else(|| c[0].to_string(), String::from);
            }
            c.get(3)
                .and_then(|m| named_entity(m.as_str()))
                .map_or_else(|| c[0].to_string(), str::to_string)
        })
        .into_owned()
}

static STRIP_BLOCKS: LazyLock<[(&'static str, Regex); 6]> = LazyLock::new(|| {
    ["script", "style", "svg", "noscript", "button", "head"].map(|tag| {
        let end = match tag {
            "head" => r"(?:</head>|<body\b[^>]*>)",
            _ => &format!("</{tag}>"),
        };
        (tag, Regex::new(&format!(r"(?is)<{tag}\b.*?{end}")).unwrap())
    })
});
static REGION_SEL: LazyLock<scraper::Selector> =
    LazyLock::new(|| scraper::Selector::parse("article, main").unwrap());

fn strip_block(html: &str, tag: &str) -> String {
    if let Some((_, re)) = STRIP_BLOCKS.iter().find(|(name, _)| *name == tag) {
        return re.replace_all(html, " ").into_owned();
    }
    Regex::new(&format!(r"(?is)<{tag}\b.*?</{tag}>"))
        .expect("a tag name makes a valid pattern")
        .replace_all(html, " ")
        .into_owned()
}

fn element_end(html: &str, tag: &str) -> usize {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut depth = 0;
    let mut at = 0;
    while let Some(i) = html[at..].find('<').map(|i| at + i) {
        if html[i..].starts_with(&close) {
            depth -= 1;
            at = i + close.len();
            if depth == 0 {
                return at;
            }
        } else {
            depth += usize::from(
                html[i..].starts_with(&open)
                    && html[i + open.len()..].starts_with(|c: char| !c.is_alphanumeric()),
            );
            at = i + 1;
        }
    }
    html.len()
}

fn lift_spans(html: &str, marker: &Regex, mut lifted: impl FnMut(&str) -> String) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(m) = marker.find(rest) {
        let end = m.start() + element_end(&rest[m.start()..], "span");
        out.push_str(&rest[..m.start()]);
        out.push_str(&lifted(&rest[m.start()..end]));
        rest = &rest[end..];
    }
    out + rest
}

fn notes_after_paragraphs(html: &str) -> String {
    let mut out = String::new();
    let mut pending = String::new();
    let mut rest = html;
    loop {
        let note = LATEX_NOTE.find(rest).map(|m| m.start());
        match (note, rest.find("</p>")) {
            (Some(n), close) if close.is_none_or(|c| n < c) => {
                let end = n + element_end(&rest[n..], "span");
                out.push_str(&rest[..n]);
                let text = LATEX_NOTE_MARK.replace_all(&rest[n..end], "");
                pending.push_str(&format!("<p>{text}</p>"));
                rest = &rest[end..];
            }
            (_, Some(c)) => {
                out.push_str(&rest[..c + 4]);
                out.push_str(&std::mem::take(&mut pending));
                rest = &rest[c + 4..];
            }
            _ => return out + &pending + rest,
        }
    }
}

fn math_as_tex(c: &regex::Captures) -> String {
    if let Some(alt) = MATH_ALTTEXT.captures(&c[1]) {
        return alt[1].to_string();
    }
    let fence = if c[1].contains(r#"display="block""#) {
        "$$"
    } else {
        "$"
    };
    TEX_ANNOTATION.captures(&c[2]).map_or_else(
        || c[0].to_string(),
        |t| format!("{fence}{}{fence}", t[1].trim()),
    )
}

fn latex_page(html: &str) -> String {
    let html = TEMPLATE_SCRIPT.replace_all(html, "$1");
    let html = LATEX_BIBLIOGRAPHY.replace_all(&html, " ");
    let html = notes_after_paragraphs(&html);
    let html = lift_spans(&html, &KATEX_HTML, |_| String::new());
    MATH_ELEMENT.replace_all(&html, math_as_tex).into_owned()
}

static EMBED_CARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)(?:<p>[^<]{1,40}</p>\s*)?(?:<figure\b[^>]*class="[^"]*kg-(?:embed|bookmark|video|audio)-card[^"]*"[^>]*>.*?</figure>|<blockquote\b[^>]*class="[^"]*twitter-tweet[^"]*"[^>]*>.*?</blockquote>|<iframe\b.*?</iframe>)"#,
    )
    .unwrap()
});
static DRAFT_NOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\[(?:CHECK|TODO|TK|FIXME)\b[^\]<]*\]").unwrap());
static IMG_TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<img\b[^>]*>").unwrap());

fn file_name_of(url: &str) -> &str {
    let path = url.split(['?', '#']).next().unwrap_or("");
    path.rsplit('/').next().unwrap_or("")
}

fn print_page(html: &str) -> String {
    let embeds = EMBED_CARD.find_iter(html).count();
    if embeds > 0 {
        println!("  dropped {embeds} embed(s): link cards, videos, tweets, iframes");
    }
    let html = EMBED_CARD.replace_all(html, " ");
    let html = FOOTNOTE_REF.replace_all(&html, "");
    let html = DRAFT_NOTE.replace_all(&html, "");
    let Some(hero) = meta_content(&html, &["og:image", "twitter:image"]) else {
        return html.into_owned();
    };
    let hero = file_name_of(&hero).to_string();
    if hero.is_empty() {
        return html.into_owned();
    }
    IMG_TAG
        .replace_all(&html, |tag: &regex::Captures| {
            let is_hero = SRC_ATTR
                .captures(&tag[0])
                .is_some_and(|src| file_name_of(&src[1]) == hero);
            if is_hero {
                println!("  dropped the page's hero image {hero} (og:image)");
                String::new()
            } else {
                tag[0].to_string()
            }
        })
        .into_owned()
}

fn surface_hidden_text(html: &str) -> String {
    let attr = |tag: &str, name: &str| {
        Regex::new(&format!(r#"\s{name}="([^"]*)""#))
            .unwrap()
            .captures(tag)
            .map(|c| c[1].to_string())
    };
    let quoted = ATTR_QUOTE.replace_all(html, |c: &regex::Captures| {
        let tag = &c[0];
        let by = [attr(tag, "author-name"), attr(tag, "author-title")]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{tag}<blockquote><p>{}</p><p>{by}</p></blockquote>",
            attr(tag, "quote").unwrap_or_default()
        )
    });
    let mut notes = Vec::new();
    let inline = INLINE_NOTE.replace_all(&quoted, |c: &regex::Captures| {
        notes.push(format!("<li>{}</li>", &c[1]));
        ""
    });
    let html = SUP_NUMBER_REF.replace_all(&inline, "");
    let html = PRE_WRAP_DIV
        .replace_all(&html, "<pre>$1</pre>")
        .into_owned();
    match notes.is_empty() {
        true => html,
        false => format!("{html}<ol>{}</ol>", notes.concat()),
    }
}

fn strip_sr_only(html: &str) -> String {
    SR_ONLY_SPAN.replace_all(html, " ").into_owned()
}

fn visible_html(html: &str) -> String {
    let mut s = strip_sr_only(html);
    for tag in ["script", "style", "svg", "noscript", "button"] {
        s = strip_block(&s, tag);
    }
    let s = HTML_COMMENT.replace_all(&s, " ");
    let mut seen = std::collections::HashSet::new();
    FIGCAPTION
        .replace_all(&s, |c: &regex::Captures| {
            if seen.insert(plain_text(&c[0])) {
                c[0].to_string()
            } else {
                " ".to_string()
            }
        })
        .into_owned()
}

fn plain_text(html: &str) -> String {
    let stripped = HTML_TAG.replace_all(html, " ");
    normalize_ws(&decode_entities(&stripped))
}

fn page_text(html: &str) -> String {
    plain_text(&visible_html(html))
}

fn is_chrome(el: scraper::ElementRef) -> bool {
    let value = el.value();
    if matches!(value.name(), "article" | "main") || el.select(&REGION_SEL).next().is_some() {
        return false;
    }
    let marked = [
        value.attr("class"),
        value.attr("id"),
        value.attr("data-testid"),
        value.attr("data-target"),
    ]
    .into_iter()
    .flatten()
    .any(|v| {
        CAMEL_HUMP
            .replace_all(v, "$1 $2")
            .to_lowercase()
            .split(|c: char| c == '-' || c == '_' || c.is_whitespace())
            .any(|t| CHROME_MARKERS.contains(&t))
    });
    marked || matches!(value.name(), "aside" | "footer" | "nav")
}

fn article_paragraphs(html: &str) -> Vec<String> {
    let doc = scraper::Html::parse_document(&visible_html(html));
    let selector = scraper::Selector::parse("p").unwrap();
    let paragraphs: Vec<_> = doc
        .select(&selector)
        .filter(|p| {
            !p.ancestors()
                .filter_map(scraper::ElementRef::wrap)
                .any(is_chrome)
        })
        .map(|p| (p, plain_text(&p.inner_html())))
        .filter(|(_, t)| !t.to_lowercase().contains(DISCLAIMER_PHRASE))
        .collect();
    let words = |t: &str| t.split_whitespace().count();
    let region = ["article", "main"].iter().find_map(|tag| {
        let mut groups: Vec<(ego_tree::NodeId, Vec<&str>)> = Vec::new();
        for (p, text) in &paragraphs {
            let outer = p
                .ancestors()
                .filter_map(scraper::ElementRef::wrap)
                .find(|a| a.value().name() == *tag);
            let Some(id) = outer.map(|a| a.id()) else {
                continue;
            };
            match groups.iter_mut().find(|g| g.0 == id) {
                Some(g) => g.1.push(text),
                None => groups.push((id, vec![text])),
            }
        }
        groups
            .into_iter()
            .max_by_key(|g| g.1.iter().map(|t| words(t)).sum::<usize>())
            .map(|g| g.1)
    });
    let all: Vec<&str> = paragraphs.iter().map(|(_, t)| t.as_str()).collect();
    region
        .unwrap_or(all)
        .into_iter()
        .filter(|t| words(t) >= EDGE_PARAGRAPH_WORDS)
        .map(str::to_string)
        .collect()
}

fn svg_chart_figures(html: &str) -> usize {
    FIGURE_BLOCK
        .find_iter(html)
        .map(|m| m.as_str().to_lowercase())
        .filter(|f| f.contains("<svg") && f.contains("<text") && !f.contains("<img"))
        .count()
}

fn warn_svg_charts(html: &str) {
    let n = svg_chart_figures(html);
    if n > 0 {
        println!(
            "  warning: {n} figures are inline SVG charts and capture drops them; screenshot each \
             one, replace its <svg> with <img src=\"file:///abs/path.png\">, and re-run with \
             --refresh <id> --html <file>"
        );
    }
}

fn page_for_model(html: &str) -> String {
    let mut s = strip_sr_only(html);
    for tag in ["script", "style", "svg", "noscript", "head"] {
        s = strip_block(&s, tag);
    }
    s = HTML_COMMENT.replace_all(&s, " ").into_owned();
    s = DATA_URI_SRC.replace_all(&s, "").into_owned();
    s = SRC_ATTR
        .replace_all(&s, |c: &regex::Captures| {
            format!("src=\"{}\"", c[1].replace('(', "%28").replace(')', "%29"))
        })
        .into_owned();
    BLANK_LINE_RUN.replace_all(&s, "\n\n").into_owned()
}

fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn comparison_form(s: &str) -> String {
    s.chars()
        .filter(|c| {
            !c.is_whitespace() && !matches!(c, '\u{2060}' | '\u{200b}' | '\u{feff}' | '\u{ad}')
        })
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' => '\'',
            '\u{201c}' | '\u{201d}' => '"',
            c => c,
        })
        .collect()
}

fn pre_runs(html: &str) -> Vec<String> {
    PRE_BLOCK
        .captures_iter(html)
        .map(|c| {
            let inner = PRE_BUTTON.replace_all(&c[1], "");
            let text = |h: &str| decode_entities(&HTML_TAG.replace_all(h, ""));
            let lines: Vec<String> = PRE_LINE
                .split(&inner)
                .map(|l| text(l).trim_end_matches('\n').to_string())
                .collect();
            normalize_code(&lines.join("\n"))
        })
        .collect()
}

fn marked_language(element: scraper::ElementRef) -> Option<String> {
    let value = element.value();
    let named = [value.attr("data-lang"), value.attr("data-language")];
    named
        .into_iter()
        .flatten()
        .map(str::to_owned)
        .chain(
            value
                .classes()
                .filter_map(|c| LANGUAGE_CLASS.captures(c).map(|m| m[1].to_owned())),
        )
        .map(|language| language.to_lowercase())
        .find(|language| {
            BARE_LANGUAGE.is_match(language)
                && !["none", "plain", "default", "undefined", "null"].contains(&language.as_str())
        })
}

fn pre_languages(html: &str) -> Vec<(String, String)> {
    let page = scraper::Html::parse_document(html);
    let (pre, code) = (
        scraper::Selector::parse("pre").unwrap(),
        scraper::Selector::parse("code").unwrap(),
    );
    page.select(&pre)
        .filter_map(|element| {
            let inner = element.select(&code).next();
            let parent = element.parent().and_then(scraper::ElementRef::wrap);
            let language = [Some(element), inner, parent]
                .into_iter()
                .flatten()
                .find_map(marked_language)?;
            Some((
                normalize_code(&element.text().collect::<String>()),
                language,
            ))
        })
        .collect()
}

fn label_fences(article: &str, html: &str) -> String {
    let marked = pre_languages(html);
    let mut lines: Vec<String> = article.split('\n').map(str::to_owned).collect();
    let mut open: Option<(usize, String)> = None;
    for index in 0..lines.len() {
        let line = lines[index].trim().to_owned();
        let fence: String = line
            .chars()
            .take_while(|c| matches!(c, '`' | '~'))
            .collect();
        match open.take() {
            None if fence.len() >= 3 => open = Some((index, fence)),
            Some((start, marker)) if line == marker => {
                let body = normalize_code(&lines[start + 1..index].join("\n"));
                let found: std::collections::BTreeSet<&String> = marked
                    .iter()
                    .filter(|(text, _)| !body.is_empty() && *text == body)
                    .map(|(_, language)| language)
                    .collect();
                if let ([language], true) = (
                    found.into_iter().collect::<Vec<_>>().as_slice(),
                    lines[start].trim() == marker,
                ) {
                    lines[start] = format!("{}{language}", lines[start].trim_end());
                }
            }
            still => open = still,
        }
    }
    lines.join("\n")
}

fn normalize_code(s: &str) -> String {
    s.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn meta_content(html: &str, keys: &[&str]) -> Option<String> {
    for key in keys {
        let value = r#"content=(?:"([^"]+)"|'([^']+)'|([^\s"'>]+))"#;
        let name = format!(r#"(?:property|name)=(?:"{key}"|'{key}'|{key}[\s/"#);
        for pat in [
            format!(r"(?i)<meta[^>]+{name}])[^>]*?{value}"),
            format!(r"(?i)<meta[^>]+{value}[^>]+{name}>])"),
            format!(r#""{key}"\s*:\s*"([^"]+)""#),
        ] {
            let pattern = Regex::new(&pat).expect("a meta key makes a valid pattern");
            if let Some(c) = pattern.captures(html) {
                let m = c
                    .get(1)
                    .or(c.get(2))
                    .or(c.get(3))
                    .expect("one alternative matched");
                return Some(decode_entities(m.as_str().trim()));
            }
        }
    }
    None
}

pub(crate) fn page_title(html: &str) -> Option<String> {
    let raw = meta_content(html, &["og:title"]).or_else(|| {
        TITLE_ELEMENT
            .captures(html)
            .map(|c| decode_entities(c[1].trim()))
    })?;
    let raw = X_POST_TITLE
        .captures(&raw)
        .map_or(raw.clone(), |c| c[1].to_string());

    let head = TITLE_SEPARATOR
        .split(&raw)
        .max_by_key(|part| part.trim().chars().count())
        .unwrap_or(&raw)
        .trim()
        .to_string();
    let mut clean = normalize_ws(&head);
    if let Some(site) = meta_content(html, &["og:site_name"]).map(|s| s.to_lowercase()) {
        while let Some(cut) = [" / ", " - ", " \u{2013} ", " \u{2014} "]
            .iter()
            .filter_map(|sep| clean.rfind(sep))
            .max()
            .filter(|&i| !site.is_empty() && clean[i..].to_lowercase().contains(&site))
        {
            clean.truncate(cut);
        }
    }
    (!clean.is_empty()).then_some(clean)
}

fn page_author(html: &str) -> Option<String> {
    LD_NAME
        .captures(html)
        .map(|c| decode_entities(c[1].trim()))
        .or_else(|| meta_content(html, &["author", "og:site_name"]))
}

pub(crate) fn url_host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    host.strip_prefix("www.").unwrap_or(host)
}

pub(crate) fn page_site(html: &str, url: &str) -> String {
    match url_host(url) {
        "x.com" | "twitter.com" => "X".to_string(),
        host => meta_content(html, &["og:site_name"]).unwrap_or_else(|| host.to_string()),
    }
}

fn page_author_or(extracted: &str, html: &str) -> String {
    match extracted {
        "" => page_author(html).unwrap_or_default(),
        author => author.to_string(),
    }
}

fn page_published(html: &str) -> Option<String> {
    meta_content(html, &["article:published_time", "datePublished"])
        .map(|s| s.chars().take(10).collect())
        .or_else(|| DATETIME_ATTR.captures(html).map(|c| c[1].to_string()))
}

struct Extraction {
    article: String,
    synopsis: String,
    author: String,
    published: String,
}

fn parse_reply(
    reply: &str,
    haystack: &str,
    pres: &[String],
    paragraphs: &[String],
) -> Result<Extraction> {
    let (article, meta) = reply
        .rsplit_once("===META===")
        .ok_or_else(|| anyhow!("reply has no ===META=== separator"))?;

    let field = |k: &str| {
        meta.lines()
            .find_map(|l| l.trim().strip_prefix(&format!("{k}:")))
            .map(|v| v.trim().trim_matches(['"', '\'']).to_string())
            .unwrap_or_default()
    };
    let synopsis = field("synopsis");
    if synopsis.is_empty() {
        bail!("META block has no synopsis");
    }
    let article = article.trim().to_string();
    fidelity_gate(&article, haystack, pres, paragraphs)?;
    Ok(Extraction {
        article,
        synopsis,
        author: field("author"),
        published: field("published"),
    })
}

const PROSE_FOLD: [char; 5] = ['*', '`', '[', ']', '\u{2197}'];

struct Folded<'a> {
    text: String,
    words: Vec<(usize, usize, &'a str)>,
}

fn fold_page(haystack: &str) -> Folded<'_> {
    let mut text = String::new();
    let mut words = Vec::new();
    for w in haystack.split_whitespace() {
        let f = comparison_form(w).replace(PROSE_FOLD, "");
        if !f.is_empty() {
            words.push((text.len(), text.len() + f.len(), w));
            text.push_str(&f);
        }
    }
    Folded { text, words }
}

fn locate(text: &str, needle: &str, cursor: usize) -> Option<(usize, usize, bool)> {
    let (start, ordered) = match text[cursor..].find(needle) {
        Some(i) => (cursor + i, true),
        None => (text.find(needle)?, false),
    };
    Some((start, start + needle.len(), ordered))
}

fn shingles(words: &[&str]) -> Vec<String> {
    if words.len() <= SHINGLE_WORDS {
        return vec![words.join(" ")];
    }
    let mut windows: Vec<String> = words
        .chunks_exact(SHINGLE_WORDS)
        .map(|c| c.join(" "))
        .collect();
    if !words.len().is_multiple_of(SHINGLE_WORDS) {
        windows.push(words[words.len() - SHINGLE_WORDS..].join(" "));
    }
    windows
}

fn longest_gap(page: &Folded, spans: &[(usize, usize)], matched: (usize, usize)) -> (usize, usize) {
    let (lo, hi) = matched;
    let (mut best, mut run, mut run_start) = ((0, 0), 0, 0);
    for (i, &(start, end, _)) in page.words.iter().enumerate() {
        if start < lo || end > hi {
            continue;
        }
        if spans.iter().any(|s| start >= s.0 && start < s.1) {
            run = 0;
            continue;
        }
        if run == 0 {
            run_start = i;
        }
        run += 1;
        if run > best.0 {
            best = (run, run_start);
        }
    }
    best
}

struct Recall {
    misses: Vec<String>,
    total: usize,
    disorder: usize,
    gap_words: usize,
    gap_at: usize,
}

fn edge_spans(text: &str, run: &str) -> Vec<(usize, usize)> {
    let edge = |s: &str| s.chars().take(CODE_EDGE_CHARS).collect::<String>();
    let head = edge(run);
    let tail_at = run
        .char_indices()
        .rev()
        .nth(CODE_EDGE_CHARS - 1)
        .map_or(0, |(i, _)| i);
    let tail = &run[tail_at..];
    text.match_indices(&head)
        .filter_map(|(s, _)| Some((s, s + text[s..].find(tail)? + tail.len())))
        .filter(|(s, e)| e - s <= 2 * run.len())
        .collect()
}

fn recall(body: &str, covers: &[String], page: &Folded) -> Recall {
    let mut spans = Vec::new();
    let mut r = Recall {
        misses: Vec::new(),
        total: 0,
        disorder: 0,
        gap_words: 0,
        gap_at: 0,
    };
    let mut cursor = 0;
    let mut matched = (usize::MAX, 0);
    for needle in covers {
        spans.extend(edge_spans(&page.text, needle));
    }
    for (i, line) in body.lines().enumerate() {
        let t = line.trim();
        let heading = t.starts_with(['#', '|']) || t.starts_with("![");
        let t = t.trim_start_matches(['-', '*', '>', '#']).trim_start();
        let t = NUMBERED_ITEM.replace(t, "").replace(PROSE_FOLD, "");
        let words: Vec<&str> = t.split_whitespace().collect();
        let head_line = i < 3 && (words.len() < SHINGLE_WORDS || t.contains(" \u{b7} "));
        if heading || head_line || words.len() < 5 {
            for cell in t.split('|') {
                let needle = comparison_form(cell);
                if let Some((s, e, _)) = Some(&needle)
                    .filter(|n| !n.is_empty())
                    .and_then(|n| locate(&page.text, n, cursor))
                {
                    spans.push((s, e));
                }
            }
            continue;
        }
        let from = cursor;
        for w in shingles(&words) {
            r.total += 1;
            match locate(&page.text, &comparison_form(&w), from) {
                None => r.misses.push(w),
                Some((s, e, ordered)) => {
                    spans.push((s, e));
                    matched = (matched.0.min(s), matched.1.max(e));
                    cursor = cursor.max(e);
                    r.disorder += usize::from(!ordered);
                }
            }
        }
    }
    (r.gap_words, r.gap_at) = longest_gap(page, &spans, matched);
    r
}

fn dequote(block: &str) -> Option<String> {
    let lines = || block.lines().filter(|l| !l.trim().is_empty());
    lines().all(|l| l.starts_with('>')).then(|| {
        normalize_code(
            &block
                .lines()
                .map(|l| {
                    l.strip_prefix('>')
                        .map_or(l, |r| r.strip_prefix(' ').unwrap_or(r))
                })
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })
}

fn fidelity_gate(
    article: &str,
    haystack: &str,
    pres: &[String],
    paragraphs: &[String],
) -> Result<()> {
    let mut covers = Vec::new();
    for block in CODE_FENCE.captures_iter(article) {
        let code = normalize_code(&block[1]);
        if code.is_empty() {
            continue;
        }
        let ok = |c: &str| {
            pres.iter().any(|p| p.contains(c))
                || comparison_form(haystack).contains(&comparison_form(c))
        };
        let dequoted = dequote(&block[1]);
        if !ok(&code) && !dequoted.as_deref().is_some_and(ok) {
            let first = code.lines().next().unwrap_or("");
            bail!("code block starting '{first}' is not an exact contiguous run from the page");
        }
        covers.extend(
            [Some(code), dequoted]
                .into_iter()
                .flatten()
                .map(|c| comparison_form(&c).replace(PROSE_FOLD, "")),
        );
    }
    covers.extend(
        MD_IMAGE
            .captures_iter(article)
            .map(|c| comparison_form(&c[1]).replace(PROSE_FOLD, "")),
    );
    let body = CODE_FENCE.replace_all(article, " ");
    let body = MD_IMAGE.replace_all(&body, " ");
    let body = unlink(&body);

    let page = fold_page(haystack);
    let r = recall(&body, &covers, &page);
    let limit = ((r.total as f64) * MISS_RATE_LIMIT).max(1.0) as usize;
    if r.misses.len() > limit {
        let examples: Vec<String> = r
            .misses
            .iter()
            .take(5)
            .map(|m| format!("  ...{m}..."))
            .collect();
        bail!(
            "{} of {} prose passages are not verbatim from the page; transcribe the page's \
             own wording exactly. Examples:\n{}",
            r.misses.len(),
            r.total,
            examples.join("\n")
        );
    }
    if r.disorder > ORDER_TOLERANCE {
        bail!(
            "{} passages appear out of page order; keep the page's order",
            r.disorder
        );
    }
    if r.gap_words > GAP_WORD_LIMIT {
        let skipped: Vec<&str> = page.words[r.gap_at..]
            .iter()
            .take(12)
            .map(|w| w.2)
            .collect();
        bail!(
            "{} consecutive page words are missing from the transcription, starting '{}'; \
             include all of the page's substantive text",
            r.gap_words,
            skipped.join(" ")
        );
    }
    edge_check(article, paragraphs)
}

fn unlink(markdown: &str) -> String {
    let markdown = SUP_SUB_TAG.replace_all(markdown, "");
    let markdown = CARET_NOTE.replace_all(&markdown, "");
    MD_LINK
        .replace_all(&markdown, |c: &regex::Captures| {
            c.get(1).or(c.get(2)).map_or("", |m| m.as_str()).to_string()
        })
        .into_owned()
}

fn edge_check(article: &str, paragraphs: &[String]) -> Result<()> {
    let folded = comparison_form(&unlink(article)).replace(PROSE_FOLD, "");
    let covered: Vec<bool> = paragraphs
        .iter()
        .map(|p| {
            let words: Vec<&str> = p.split_whitespace().collect();
            let windows = (0..=words.len().saturating_sub(EDGE_WINDOW_WORDS))
                .step_by(EDGE_WINDOW_WORDS / 2)
                .map(|i| {
                    let window = words[i..words.len().min(i + EDGE_WINDOW_WORDS)].join(" ");
                    folded.contains(&comparison_form(&window).replace(PROSE_FOLD, ""))
                })
                .collect::<Vec<_>>();
            windows.iter().filter(|&&w| w).count() * 2 >= windows.len()
        })
        .collect();
    let first = covered.iter().position(|&c| c).unwrap_or(paragraphs.len());
    let after = covered.iter().rposition(|&c| c).map_or(0, |i| i + 1);
    let words = |ps: &[String]| {
        ps.iter()
            .map(|p| p.split_whitespace().count())
            .sum::<usize>()
    };
    for (edge, missing) in [
        ("start", &paragraphs[..first]),
        ("end", &paragraphs[after..]),
    ] {
        if words(missing) > EDGE_WORD_LIMIT {
            let lead: Vec<&str> = missing[0].split_whitespace().take(12).collect();
            bail!(
                "{} page words at the {edge} of the article are missing from the transcription, \
                 starting '{}'; include all of the page's substantive text",
                words(missing),
                lead.join(" ")
            );
        }
    }
    Ok(())
}

fn yaml_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

struct SourceMeta<'a> {
    sid: &'a str,
    title: &'a str,
    author: &'a str,
    url: &'a str,
    site: &'a str,
    captured_at: &'a str,
    published: &'a str,
    tags: &'a [String],
    synopsis: &'a str,
}

fn yaml_scalar(s: &str) -> String {
    let probe = format!("k: {s}\n");
    let plain_ok = !s.is_empty()
        && !s.contains(['\n', '\r'])
        && serde_norway::from_str::<serde_norway::Value>(&probe)
            .ok()
            .and_then(|v| v.get("k")?.as_str().map(|parsed| parsed == s))
            == Some(true);
    if plain_ok {
        s.to_string()
    } else {
        yaml_quote(s)
    }
}

fn record_yaml(m: &SourceMeta) -> String {
    let author = if m.author.is_empty() {
        "''".to_string()
    } else {
        yaml_quote(m.author)
    };
    let site = if m.site.is_empty() {
        String::new()
    } else {
        format!("site: {}\n", yaml_quote(m.site))
    };
    let mut out = format!(
        "id: {}\ntitle: {}\nauthor: {author}\nurl: {}\n{site}captured_at: {}\n",
        yaml_scalar(m.sid),
        yaml_quote(m.title),
        yaml_scalar(m.url),
        yaml_quote(m.captured_at),
    );
    if !m.published.is_empty() {
        out += &format!("published_at: {}\n", yaml_quote(m.published));
    }
    if m.tags.is_empty() {
        out += "tags: []\n";
    } else {
        out += "tags:\n";
        for t in m.tags {
            out += &format!("- {}\n", yaml_scalar(t));
        }
    }
    out += &format!("synopsis: {}\n", yaml_quote(m.synopsis));
    out
}

pub fn prepend_sources_md(text: &str, entry: &[String], edition: &str, queued: usize) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let collecting_line = format!("_Collecting: `{edition}` ({queued} queued)._");
    let marker = format!("_Collecting: `{edition}` (");
    if let Some(i) = lines.iter().position(|l| l.starts_with(&marker)) {
        lines[i] = collecting_line;
    } else {
        let last_meta = lines
            .iter()
            .take(20)
            .enumerate()
            .filter(|(_, l)| l.starts_with('_'))
            .map(|(i, _)| i)
            .next_back()
            .unwrap_or(2);
        let at = (last_meta + 1).min(lines.len());
        lines.splice(at..at, [String::new(), collecting_line]);
    }
    prepend_entry(&lines.join("\n"), entry)
}

fn sources_md_entry(m: &SourceMeta, release: &str) -> Vec<String> {
    let dash = '\u{2014}';
    let mut lines = vec![
        if m.author.is_empty() {
            format!("## {}", m.title)
        } else {
            format!("## {} {dash} {}", m.title, m.author)
        },
        String::new(),
        format!("- ID: `{}`", m.sid),
        format!("- Source: {}", m.url),
    ];
    if !m.published.is_empty() {
        lines.push(format!("- Published: {}", m.published));
    }
    lines.push(format!("- Captured: {}", m.captured_at));
    if !m.tags.is_empty() {
        lines.push(format!("- Tags: {}", m.tags.join(", ")));
    }
    lines.push(format!("- Release: {release}"));
    lines.push(String::new());
    lines.push(m.synopsis.to_string());
    lines
}

fn capture_prompt(html: &str, url: &str) -> Result<String> {
    Ok(format!(
        "<page>\n{}\n</page>\n\n{}\n",
        page_for_model(html),
        fs::read_to_string(crate::util::prompts_path("capture.md"))
            .context("reading prompts/capture.md")?
            .replace("{url}", url)
            .trim()
    ))
}

type StateLock = caller::RepoLock;

fn publish_source(
    m: &SourceMeta,
    src_dir: &Path,
    edition: Option<&str>,
    article: Option<&str>,
    mode: Option<crate::model::kinds::ContentMode>,
) -> Result<()> {
    write_atomic(src_dir.join("record.yaml"), record_yaml(m))?;
    let sources_path = PathBuf::from("sources.md");
    let sources_text = fs::read_to_string(&sources_path).context("reading sources.md")?;
    let text = match edition {
        Some(edition) => {
            let queued = crate::plan_cmd::add_source(edition, m.sid, article, mode)?;
            let entry = sources_md_entry(m, &format!("queued for `{edition}`"));
            prepend_sources_md(&sources_text, &entry, edition, queued)
        }
        None => prepend_entry(&sources_text, &sources_md_entry(m, "library only")),
    };
    write_atomic(&sources_path, text)?;
    Ok(())
}

fn prepend_entry(text: &str, entry: &[String]) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let first_entry = lines
        .iter()
        .position(|l| l.starts_with("## "))
        .unwrap_or(lines.len());
    let mut block: Vec<String> = entry.to_vec();
    block.push(String::new());
    lines.splice(first_entry..first_entry, block);
    lines.join("\n").trim_end().to_string() + "\n"
}

fn target_edition(root: &Path, edition: Option<&str>) -> Result<(String, Option<String>)> {
    let edition = match edition {
        Some(e) => e.to_string(),
        None => intake_edition(root)?,
    };
    let edition = crate::plan_cmd::intake_edition_for(root, &edition)?;
    let new_toml = if Path::new("editions").join(&edition).exists() {
        None
    } else {
        let toml = fs::read_to_string(root.join("magazine.toml"))?;
        Some(set_intake_edition(&toml, &edition)?)
    };
    Ok((edition, new_toml))
}

fn iso_now() -> String {
    let s = caller::now_stamp();
    let (date, time) = s.split_at(11);
    format!("{date}{}Z", time.replace('-', ":"))
}

fn intake_edition(root: &Path) -> Result<String> {
    crate::render::magazine_toml(root)?
        .get("intake")
        .and_then(|t| t.get("edition"))
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .context("no --edition and no [intake] edition in magazine.toml")
}

fn toml_comment_start(line: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match (quote, ch) {
            (Some('"'), '\\') => escaped = true,
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(ch),
            (None, '#') => return Some(idx),
            _ => {}
        }
    }
    None
}

fn set_intake_edition(text: &str, edition: &str) -> Result<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let section = lines
        .iter()
        .position(|l| l.trim() == "[intake]")
        .context("magazine.toml has no [intake] table")?;
    let key = lines
        .iter()
        .skip(section + 1)
        .take_while(|l| !l.starts_with('['))
        .position(|l| l.split('=').next().is_some_and(|k| k.trim() == "edition"))
        .context("magazine.toml [intake] has no edition key")?;
    let line = &mut lines[section + 1 + key];
    let comment = toml_comment_start(line).map_or("", |i| &line[i..]);
    let tail = if comment.is_empty() {
        String::new()
    } else {
        format!(" {comment}")
    };
    *line = format!("edition = \"{edition}\"{tail}");
    let out = lines.join("\n") + "\n";
    out.parse::<toml::Table>()
        .context("magazine.toml no longer parses after the edition rewrite")?;
    Ok(out)
}

const IMAGE_WORKERS: usize = 8;

fn download_images(urls: &[String], media_dir: &Path) -> Vec<Result<String>> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..IMAGE_WORKERS.min(urls.len()) {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(url) = urls.get(index) else { break };
                let stem = media_dir.join(format!("{:03}", index + 1));
                let name = curl_image(url, &stem)
                    .map(|dest| format!("media/{}", dest.file_name().unwrap().to_string_lossy()));
                done.lock().unwrap().push((index, name));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, name)| name).collect()
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let next = (row[j + 1] + 1)
                .min(row[j] + 1)
                .min(prev + usize::from(ca != *cb));
            prev = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

fn snap_image_urls(article: &str, html: &str) -> String {
    let srcs: Vec<String> = SRC_ATTR
        .captures_iter(html)
        .map(|c| decode_entities(&c[1]))
        .collect();
    REMOTE_MD_IMAGE
        .replace_all(article, |c: &regex::Captures| {
            let url = &c[1];
            let nearest = srcs
                .iter()
                .map(|src| (edit_distance(url, src), src))
                .min_by_key(|(d, _)| *d)
                .filter(|(d, _)| (1..=3).contains(d));
            match nearest {
                Some((_, src)) => c[0].replace(url, src),
                None => c[0].to_string(),
            }
        })
        .into_owned()
}

fn localize_images(article: &str, media_dir: &Path) -> Result<(String, usize)> {
    let mut urls: Vec<String> = Vec::new();
    for c in REMOTE_MD_IMAGE.captures_iter(article) {
        if !urls.iter().any(|u| *u == c[1]) {
            urls.push(c[1].to_string());
        }
    }
    let downloads = download_images(&urls, media_dir);
    let mapping: Vec<(String, String)> = urls
        .into_iter()
        .zip(downloads)
        .map(|(url, local)| local.map(|local| (url, local)))
        .collect::<Result<_>>()?;
    let lookup: std::collections::HashMap<&str, &str> = mapping
        .iter()
        .map(|(url, local)| (url.as_str(), local.as_str()))
        .collect();
    let out = MD_IMAGE
        .replace_all(article, |c: &regex::Captures| {
            let whole = &c[0];
            let Some(open) = whole.rfind("](") else {
                return whole.to_string();
            };
            let target = whole[open + 2..whole.len() - 1].trim();
            let url = target.split_whitespace().next().unwrap_or(target);
            match lookup.get(url) {
                Some(local) => format!("![{}]({local})", &c[1]),
                None => whole.to_string(),
            }
        })
        .into_owned();
    for c in MD_IMAGE_TARGET.captures_iter(&out) {
        let valid = c[1]
            .strip_prefix("media/")
            .is_some_and(crate::curate::safe_media_file);
        if !valid {
            bail!(
                "article still references a non-local or unsafe image: {}",
                &c[1]
            );
        }
    }
    Ok((out, mapping.len()))
}

#[derive(clap::Args)]
pub struct CaptureArgs {
    #[arg(required_unless_present = "refresh")]
    pub url: Option<String>,
    #[arg(
        long,
        conflicts_with_all = ["url", "edition", "article", "mode", "tags", "title", "author", "published"],
        help = "Re-transcribe an existing source (by id) from the URL in its record.yaml, or from --html, through the same fidelity gate: replaces its article.md, changed media, synopsis, and sources.md entry; touches no plan or edition"
    )]
    pub refresh: Option<String>,
    #[arg(
        long,
        help = "Edition whose plan.yaml gets the source (default: [intake] edition in magazine.toml; a new edition becomes the intake edition)"
    )]
    pub edition: Option<String>,
    #[arg(long, help = "Comma-separated tags for record.yaml")]
    pub tags: Option<String>,
    #[arg(long, help = "Override the extracted title")]
    pub title: Option<String>,
    #[arg(long, help = "Override the extracted author")]
    pub author: Option<String>,
    #[arg(long, help = "Override the extracted publish date (YYYY-MM-DD)")]
    pub published: Option<String>,
    #[arg(
        long,
        help = "Saved HTML to capture from instead of fetching the URL (for pages curl cannot reach: login walls, JS-rendered apps). The URL is still recorded and still derives the source id"
    )]
    pub html: Option<PathBuf>,
    #[arg(
        long,
        help = "Join this existing article row in the edition's plan.yaml instead of getting a row of its own"
    )]
    pub article: Option<String>,
    #[arg(
        long,
        help = "Content mode for the new plan row (default: article; verbatim only when asked)"
    )]
    pub mode: Option<crate::model::kinds::ContentMode>,
    #[arg(
        long = "library-only",
        conflicts_with_all = ["edition", "article", "mode"],
        help = "Record the source in the library only: no plan row, no intake change (for sources a standalone card or a later issue will use)"
    )]
    pub library_only: bool,
    #[arg(long, default_value = "sonnet")]
    pub model: String,
}

const MIN_PAGE_WORDS: usize = 20;

fn enough_text(article: &str, url: &str) -> Result<()> {
    let words = article.split_whitespace().count();
    anyhow::ensure!(
        words >= MIN_PAGE_WORDS,
        "{url} gave {words} words of text; the page is probably drawn by JavaScript. \
         Save its DOM from a browser and pass it as --html <file>, or capture a page that prints the text"
    );
    Ok(())
}

fn pdf_to_extraction(pdf: &Path) -> Result<Extraction> {
    let article = pdf_text::transcribe(pdf)?.trim().to_string() + "\n";
    if article.split_whitespace().count() < 50 {
        bail!("got almost no text out of {}", pdf.display());
    }
    let unreadable = article.matches(pdf_text::UNREADABLE).count();
    if unreadable > 0 {
        println!(
            "  {unreadable} math glyph(s) in TeX fonts carry no Unicode mapping; set as {} in article.md",
            pdf_text::UNREADABLE
        );
    }
    let tail = article.split("Abstract").nth(1).unwrap_or(&article);
    let synopsis = tail
        .split_whitespace()
        .take(40)
        .collect::<Vec<_>>()
        .join(" ");
    Ok(Extraction {
        article,
        synopsis,
        author: pdf_text::info(pdf, b"Author")
            .unwrap_or_default()
            .replace("; ", ", "),
        published: String::new(),
    })
}

fn pdf_title(article: &str) -> Option<String> {
    article
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| {
            l.trim_start_matches(['#', ' '])
                .trim_end_matches(':')
                .trim()
                .to_string()
        })
        .filter(|t| !t.is_empty())
}

fn served_as_pdf(url: &str) -> bool {
    Command::new("curl")
        .args(["-sIL", "--max-time", "30", "-A", USER_AGENT])
        .args(["-o", "/dev/null", "-w", "%{content_type}"])
        .arg(url)
        .output()
        .is_ok_and(|o| o.stdout.starts_with(b"application/pdf"))
}

fn fetched_pdf(url: &str) -> Result<Option<PathBuf>> {
    static PDF_SEQ: AtomicUsize = AtomicUsize::new(0);
    if !url
        .split('?')
        .next()
        .unwrap_or("")
        .to_lowercase()
        .ends_with(".pdf")
        && !served_as_pdf(url)
    {
        return Ok(None);
    }
    fs::create_dir_all(RAW_DIR)?;
    let seq = PDF_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = PathBuf::from(RAW_DIR).join(format!("fetched-{}-{seq}.pdf", std::process::id()));
    let out = Command::new("curl")
        .args(["-sL", "--max-time", "180", "-A", USER_AGENT, "--fail", "-o"])
        .arg(&tmp)
        .arg(url)
        .output()
        .context("spawning curl")?;
    if !out.status.success() {
        let _ = fs::remove_file(&tmp);
        bail!(
            "fetching {url} failed (curl exit {})",
            out.status.code().unwrap_or(-1)
        );
    }
    let magic = fs::read(&tmp)?;
    if !magic.starts_with(b"%PDF") {
        let _ = fs::remove_file(&tmp);
        return Ok(None);
    }
    Ok(Some(tmp))
}

fn transcribe(html: &str, url: &str, sid: &str, spec: &ModelSpec) -> Result<(Extraction, String)> {
    let html = &surface_hidden_text(html);
    let haystack = page_text(html);
    let pres = pre_runs(html);
    let paragraphs = article_paragraphs(html);
    let prompt = capture_prompt(html, url)?;
    let caller = Caller::new(Path::new(RAW_DIR));
    let extraction = caller.call_with_parse(&format!("capture {sid}"), spec, &prompt, |reply| {
        parse_reply(reply, &haystack, &pres, &paragraphs)
    })?;
    Ok((extraction, caller.cost_label()))
}

fn split_tags(tags: Option<&str>) -> Vec<String> {
    tags.unwrap_or("")
        .split(',')
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

fn launch_mode(article: &str, sid: &str) -> Option<crate::model::kinds::ContentMode> {
    let caller = Caller::new(Path::new(RAW_DIR));
    match crate::modelcard::detect_launch(&caller, &format!("detect {sid}"), article) {
        Ok(models) if !models.is_empty() => {
            println!("  model launch post ({}): queued as a model_card row; pass --mode article to keep it a plain article", models.join(", "));
            Some(crate::model::kinds::ContentMode::ModelCard)
        }
        Ok(_) => brief_mode(&caller, article, sid),
        Err(e) => {
            println!("  model launch check failed ({e:#}); queued as an article, pass --mode model_card if it is a launch post");
            None
        }
    }
}

fn brief_mode(
    caller: &Caller,
    article: &str,
    sid: &str,
) -> Option<crate::model::kinds::ContentMode> {
    use crate::model::kinds::ContentMode;
    match crate::kind::detect_kind(caller, &format!("kind {sid}"), article) {
        Ok(kind) if kind == "think_piece" => {
            println!(
                "  think piece: queued as key ideas; pass --mode article to keep it a feature"
            );
            Some(ContentMode::KeyIdeas)
        }
        Ok(kind) if kind == "news" => {
            println!("  news, nothing to apply: queued as a one-page brief; pass --mode article to keep it a feature");
            Some(ContentMode::Brief)
        }
        Ok(_) => None,
        Err(e) => {
            println!("  kind check failed ({e:#}); queued as an article, pass --mode brief or key_ideas to change it");
            None
        }
    }
}

type ResolvedInput = (Option<PathBuf>, String, Option<Extraction>);

fn resolve_input(html_file: Option<&Path>, url: &str) -> Result<ResolvedInput> {
    let pdf = match html_file {
        Some(p) => fs::read(p)
            .with_context(|| format!("reading {}", p.display()))?
            .starts_with(b"%PDF")
            .then(|| p.to_path_buf()),
        None => fetched_pdf(url)?,
    };
    match &pdf {
        Some(p) => Ok((pdf.clone(), String::new(), Some(pdf_to_extraction(p)?))),
        None => {
            let html = match html_file {
                Some(p) => {
                    let bytes = fs::read(p).with_context(|| format!("reading {}", p.display()))?;
                    decode_page(&bytes, "")?
                }
                None => match crate::xarticle::page_for(url)? {
                    Some(page) => page,
                    None => curl_text(url)?,
                },
            };
            Ok((None, print_page(&latex_page(&html)), None))
        }
    }
}

fn write_raw(pdf: Option<&PathBuf>, html: &str, sid: &str) -> Result<()> {
    fs::create_dir_all(RAW_DIR)?;
    let ext = if pdf.is_some() { "pdf" } else { "html" };
    let raw_path = PathBuf::from(RAW_DIR).join(format!("{sid}.{ext}"));
    match pdf {
        Some(p) => {
            fs::copy(p, &raw_path)?;
        }
        None => {
            fs::write(&raw_path, html)
                .with_context(|| format!("writing {}", raw_path.display()))?;
        }
    }
    println!("  {sid}");
    println!("  raw {ext}: {}", raw_path.display());
    Ok(())
}

fn curate_source(
    src_dir: &Path,
    extraction_article: &str,
    html: &str,
    title: &str,
    url: &str,
    spec: &ModelSpec,
) -> Result<(String, usize)> {
    let media_dir = src_dir.join("media");
    fs::create_dir_all(&media_dir)?;
    let labeled = snap_image_urls(&label_fences(extraction_article, html), html);
    let curated = localize_images(&labeled, &media_dir)
        .and_then(|(article, _)| crate::curate::curate(&article, title, &media_dir, spec))
        .and_then(|article| enough_text(&article, url).map(|()| article));
    let article = match curated {
        Ok(v) => v,
        Err(e) => {
            let _ = fs::remove_dir_all(src_dir);
            return Err(e);
        }
    };
    let image_count = fs::read_dir(&media_dir)?.count();
    write_atomic(
        src_dir.join("article.md"),
        article.trim_end().to_string() + "\n",
    )?;
    Ok((article, image_count))
}

pub fn run(args: &CaptureArgs) -> Result<i32> {
    if let Some(sid) = &args.refresh {
        return refresh(args, sid);
    }
    let spec = &ModelSpec::parse(&args.model)?;
    let url = args.url.as_deref().context("pass a URL or --refresh")?;
    let (edition, tags, mode) = (args.edition.as_deref(), args.tags.as_deref(), args.mode);
    let (title_override, author_override, published_override) = (
        args.title.as_deref(),
        args.author.as_deref(),
        args.published.as_deref(),
    );
    let (html_file, join_article) = (args.html.as_deref(), args.article.as_deref());
    let (pdf, html, pre_extraction) = resolve_input(html_file, url)?;
    let title = title_override
        .map(str::to_string)
        .or_else(|| pdf.as_ref().and_then(|p| pdf_text::info(p, b"Title")))
        .or_else(|| pre_extraction.as_ref().and_then(|e| pdf_title(&e.article)))
        .or_else(|| page_title(&html))
        .ok_or_else(|| anyhow!("could not extract a title from {url}; pass --title"))?;
    let sid = source_id(&title, url);
    let src_dir = PathBuf::from("library/sources").join(&sid);
    if src_dir.exists() {
        bail!("{} already exists", src_dir.display());
    }

    let root = Path::new(".");
    let (edition, new_toml) = match args.library_only {
        true => (None, None),
        false => {
            let (edition, toml) = target_edition(root, edition)?;
            (Some(edition), toml)
        }
    };
    let edition = edition.as_deref();
    if let (Some(edition), Some(article)) = (edition, join_article) {
        crate::plan_cmd::check_join(edition, article)?;
    }

    write_raw(pdf.as_ref(), &html, &sid)?;
    warn_svg_charts(&html);

    let (extraction, model_cost) = match pre_extraction {
        Some(e) => {
            println!("    pdf text converted directly, no model call");
            (e, "$0.00".to_string())
        }
        None => transcribe(&html, url, &sid, spec)?,
    };

    let (article, image_count) =
        curate_source(&src_dir, &extraction.article, &html, &title, url, spec)?;

    let captured_at = iso_now();
    let author =
        author_override.map_or_else(|| page_author_or(&extraction.author, &html), str::to_string);
    let published = published_override
        .map(str::to_string)
        .or_else(|| (!extraction.published.is_empty()).then(|| extraction.published.clone()))
        .or_else(|| page_published(&html))
        .unwrap_or_default();
    let tags = split_tags(tags);
    let meta = SourceMeta {
        sid: &sid,
        title: &title,
        author: &author,
        url,
        site: &page_site(&html, url),
        captured_at: &captured_at,
        published: &published,
        tags: &tags,
        synopsis: &extraction.synopsis,
    };
    let mode = mode.or_else(|| {
        (join_article.is_none() && edition.is_some()).then(|| launch_mode(&article, &sid))?
    });
    let lock = StateLock::acquire()?;
    let was_new_edition = edition.is_some_and(|ed| !root.join("editions").join(ed).exists());
    publish_source(&meta, &src_dir, edition, join_article, mode)?;
    if let Some(ed) = edition.filter(|_| was_new_edition || new_toml.is_some()) {
        let fresh_toml = fs::read_to_string(root.join("magazine.toml"))?;
        write_atomic(
            root.join("magazine.toml"),
            set_intake_edition(&fresh_toml, ed)?,
        )?;
    }
    drop(lock);

    println!(
        "  captured: {} words, {image_count} images, {} ({model_cost})",
        article.split_whitespace().count(),
        edition.map_or_else(
            || format!("library only, id {sid}"),
            |e| format!("queued for {e}")
        )
    );
    if let Some(e) = edition {
        println!(
            "  next: capture the rest of the batch into {e}, then mag group {e} (themed issues), then mag produce"
        );
    }
    Ok(0)
}

fn replace_sources_md_entry(text: &str, m: &SourceMeta) -> Result<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let id_line = format!("- ID: `{}`", m.sid);
    let id_at = lines
        .iter()
        .position(|l| *l == id_line)
        .with_context(|| format!("sources.md has no entry for {}", m.sid))?;
    let start = (0..id_at)
        .rev()
        .find(|&i| lines[i].starts_with("## "))
        .context("sources.md entry has no heading")?;
    let end = lines[id_at..]
        .iter()
        .position(|l| l.starts_with("## "))
        .map_or(lines.len(), |i| id_at + i);
    let release = lines[start..end]
        .iter()
        .find_map(|l| l.strip_prefix("- Release: "))
        .context("sources.md entry has no Release line")?
        .to_string();
    let mut block = sources_md_entry(m, &release);
    block.push(String::new());
    lines.splice(start..end, block);
    Ok(lines.join("\n").trim_end().to_string() + "\n")
}

fn sync_media(staged: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    for file in fs::read_dir(staged)? {
        let from = file?.path();
        let to = dest.join(from.file_name().context("media file without a name")?);
        if fs::read(&to).ok().as_deref() != Some(fs::read(&from)?.as_slice()) {
            fs::copy(&from, &to)?;
            println!("  media: wrote {}", to.display());
        }
    }
    for file in fs::read_dir(dest)? {
        let path = file?.path();
        if !staged
            .join(path.file_name().context("media file without a name")?)
            .exists()
        {
            fs::remove_file(&path)?;
            println!("  media: removed {}", path.display());
        }
    }
    Ok(())
}

fn refresh(args: &CaptureArgs, sid: &str) -> Result<i32> {
    let spec = &ModelSpec::parse(&args.model)?;
    let src_dir = PathBuf::from("library/sources").join(sid);
    let record: SourceRecord = read_spec(&src_dir.join("record.yaml"))?;
    let (pdf, html, pre_extraction) = resolve_input(args.html.as_deref(), &record.url)?;
    write_raw(pdf.as_ref(), &html, sid)?;
    warn_svg_charts(&html);
    let extraction = match pre_extraction {
        Some(e) => e,
        None => transcribe(&html, &record.url, sid, spec)?.0,
    };
    let staged = PathBuf::from(RAW_DIR).join(format!("refresh-{sid}"));
    let _ = fs::remove_dir_all(&staged);
    fs::create_dir_all(staged.join("media"))?;
    let labeled = snap_image_urls(&label_fences(&extraction.article, &html), &html);
    let (article, _) = localize_images(&labeled, &staged.join("media"))?;
    let article = crate::curate::curate(&article, &record.title, &staged.join("media"), spec)?;
    let image_count = fs::read_dir(staged.join("media"))?.count();
    sync_media(&staged.join("media"), &src_dir.join("media"))?;
    fs::remove_dir_all(&staged)?;
    write_atomic(
        src_dir.join("article.md"),
        article.trim_end().to_string() + "\n",
    )?;
    let meta = SourceMeta {
        sid,
        title: &record.title,
        author: record.author.as_deref().unwrap_or_default(),
        url: &record.url,
        site: &record
            .site
            .clone()
            .unwrap_or_else(|| page_site(&html, &record.url)),
        captured_at: &record.captured_at,
        published: record.published_at.as_deref().unwrap_or_default(),
        tags: &record.tags,
        synopsis: &extraction.synopsis,
    };
    let _lock = StateLock::acquire()?;
    write_atomic(src_dir.join("record.yaml"), record_yaml(&meta))?;
    let sources = fs::read_to_string("sources.md").context("reading sources.md")?;
    write_atomic("sources.md", replace_sources_md_entry(&sources, &meta)?)?;
    println!(
        "  refreshed: {} words, {image_count} images; plans and editions untouched",
        article.split_whitespace().count()
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn print_page_drops_embeds_draft_notes_and_the_hero_image() {
        let html = r#"<meta property="og:image" content="https://s.test/size/w1200/hero.jpg"><img src="https://s.test/hero.jpg"><p>Body [CHECK: verify] text.</p><p>ps. socials</p><figure class="kg-card kg-embed-card"><blockquote class="twitter-tweet">tweet</blockquote></figure><figure class="kg-card kg-bookmark-card"><a>Link</a></figure><img src="https://s.test/chart.png">"#;
        let page = print_page(html);
        assert!(!page.contains(r#"<img src="https://s.test/hero.jpg">"#));
        assert!(!page.contains("tweet") && !page.contains("socials") && !page.contains("Link"));
        assert!(page.contains("Body text.") && page.contains("chart.png"));
    }

    #[test]
    fn a_camel_case_discussion_widget_is_chrome() {
        let doc = scraper::Html::parse_fragment(
            r#"<div data-target="DiscussionEvents"><p>a comment</p></div>"#,
        );
        let sel = scraper::Selector::parse("div").unwrap();
        assert!(is_chrome(doc.select(&sel).next().unwrap()));
    }

    #[test]
    fn a_quoted_attribute_holding_markup_stays_inside_its_tag() {
        let html =
            r#"<div data-props="{&quot;html&quot;:&quot;&lt;p>a comment&lt;/p>&quot;}">Body</div>"#;
        assert_eq!(HTML_TAG.replace_all(html, "").trim(), "Body");
    }

    #[test]
    fn superscript_tags_do_not_count_against_verbatim_prose() {
        assert_eq!(
            unlink("level is 2<sup>128</sup> for [ML-DSA](https://x.test)"),
            "level is 2128 for ML-DSA"
        );
    }

    #[test]
    fn inline_svg_charts_in_figures_are_counted() {
        let html = r#"<figure><svg><text>0.7</text></svg></figure><figure><img src="a.png"><svg><text>x</text></svg></figure><figure><svg><path/></svg></figure>"#;
        assert_eq!(svg_chart_figures(html), 1);
    }

    #[test]
    fn attribute_quotes_surface_and_footnote_refs_drop() {
        let html = r#"<p>For everyone<a href="/f1"><sup>1</sup></a>: try it.</p><uni-quote quote="It is fast." author-name="Ana" author-title="CTO, Acme"></uni-quote>"#;
        let text = page_text(&surface_hidden_text(html));
        assert!(text.contains("For everyone: try it."));
        assert!(text.contains("It is fast. Ana, CTO, Acme"));
        let page = "<p>Spontaneous misalignment<sup>1</sup> is rare.</p><ol><li>By spontaneous we mean in-context.</li></ol>";
        let reply =
            "Spontaneous misalignment^1 is rare.\n\n^1: By spontaneous we mean in-context.\n";
        assert!(fidelity_gate(reply, &page_text(&surface_hidden_text(page)), &[], &[]).is_ok());
        let trace = r#"<div class="text-sm whitespace-pre-wrap">You are {agent}.\nRun it.</div>"#;
        assert!(surface_hidden_text(trace).contains("<pre>You are {agent}."));
        let distill = "<p>Spontaneous misalignment<d-footnote>By spontaneous we mean in-context.</d-footnote> is rare.</p>";
        assert!(fidelity_gate(reply, &page_text(&surface_hidden_text(distill)), &[], &[]).is_ok());
    }

    #[test]
    fn a_miscopied_image_url_snaps_to_the_page_source() {
        let html = r#"<img src="https://pbs.test/media/HVgAZymawAAx2IG.jpg">"#;
        let article =
            "![a](https://pbs.test/media/HVgAZymawAAAx2IG.jpg)\n![b](https://other.test/far.png)";
        let snapped = snap_image_urls(article, html);
        assert!(snapped.contains("(https://pbs.test/media/HVgAZymawAAx2IG.jpg)"));
        assert!(snapped.contains("(https://other.test/far.png)"));
    }

    #[test]
    fn image_src_parentheses_reach_the_model_percent_encoded() {
        let page = page_for_model(r#"<img src="https://x.test/a_image%20(53).png">"#);
        assert!(page.contains(r#"src="https://x.test/a_image%20%2853%29.png""#));
    }

    #[test]
    fn parallel_downloads_keep_numbering_by_first_appearance() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                std::thread::spawn(move || {
                    let mut stream = stream.unwrap();
                    let mut buf = [0u8; 1024];
                    let n = stream.read(&mut buf).unwrap();
                    let request = String::from_utf8_lossy(&buf[..n]).into_owned();
                    let id: u64 = request.split("/img").nth(1).unwrap()[..2].parse().unwrap();
                    std::thread::sleep(std::time::Duration::from_millis((20 - id) * 15));
                    let body = format!("body-{id}");
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    stream.write_all(head.as_bytes()).unwrap();
                    stream.write_all(body.as_bytes()).unwrap();
                });
            }
        });
        let url = |id: u64| format!("http://127.0.0.1:{port}/img{id:02}.png");
        let ids = [3u64, 1, 3, 17, 5, 2, 9, 11, 13, 4, 6, 7, 8, 10, 12];
        let article: String = ids
            .iter()
            .map(|id| format!("![a]({})\n\n", url(*id)))
            .collect();
        let dir = std::env::temp_dir().join(format!("mag-localize-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let (out, count) = localize_images(&article, &dir).unwrap();
        let mut unique: Vec<u64> = vec![];
        for id in ids {
            if !unique.contains(&id) {
                unique.push(id);
            }
        }
        assert_eq!(count, unique.len());
        for (index, id) in unique.iter().enumerate() {
            let name = format!("{:03}.png", index + 1);
            assert!(out.contains(&format!("(media/{name})")));
            assert_eq!(
                fs::read_to_string(dir.join(&name)).unwrap(),
                format!("body-{id}")
            );
        }
        assert!(!out.contains("http://"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_latin1_page_is_decoded_by_its_header_or_its_meta_tag() {
        let page = b"<html><head><meta charset=\"iso-8859-1\"></head>caf\xe9</html>";
        assert!(decode_page(page, "text/html")
            .unwrap()
            .ends_with("caf\u{e9}</html>"));
        let bare = b"caf\xe9";
        assert_eq!(
            decode_page(bare, "text/html; charset=ISO-8859-1").unwrap(),
            "caf\u{e9}"
        );
    }

    #[test]
    fn a_page_without_a_charset_is_utf8_and_an_unknown_charset_fails() {
        assert_eq!(
            decode_page("caf\u{e9}".as_bytes(), "text/html").unwrap(),
            "caf\u{e9}"
        );
        let error = decode_page(b"x", "text/html; charset=klingon").unwrap_err();
        assert!(error.to_string().contains("klingon"), "{error}");
    }

    #[test]
    fn a_bom_picks_the_encoding_and_a_utf8_bom_is_stripped() {
        assert_eq!(decode_page(b"\xef\xbb\xbfhi", "").unwrap(), "hi");
        assert_eq!(decode_page(b"\xff\xfeh\x00i\x00", "").unwrap(), "hi");
        assert_eq!(decode_page(b"\xfe\xff\x00h\x00i", "").unwrap(), "hi");
    }

    #[test]
    fn a_webp_becomes_a_png_of_the_same_pixels() {
        let webp = include_bytes!("../tests/capture_fixtures/tiny.webp");
        let image = image::load_from_memory(&to_png(webp).expect("decodes"))
            .expect("a PNG")
            .into_rgb8();
        assert_eq!(image.dimensions(), (3, 2));
        assert_eq!(&image.as_raw()[..6], &[255, 0, 0, 0, 255, 0]);
    }

    #[test]
    fn minified_meta_and_json_ld_give_title_site_and_author() {
        let html = "<title>Genie 4: A new world \u{2014} Google DeepMind</title>\
                    <meta content=\"Genie 4: A new world\" property=og:title>\
                    <meta content=\"Google DeepMind\" property=og:site_name>";
        assert_eq!(page_title(html).unwrap(), "Genie 4: A new world");
        assert_eq!(
            page_site(html, "https://deepmind.google/blog/x/"),
            "Google DeepMind"
        );
        assert_eq!(page_site("", "https://www.example.com/p"), "example.com");
        assert_eq!(page_site("", "https://x.com/a/article/1"), "X");
        let ld = r#"{"author":{"@type":"Organization","name":"Anthropic"}}"#;
        assert_eq!(page_author(ld).unwrap(), "Anthropic");
        assert_eq!(page_author(html).unwrap(), "Google DeepMind");
    }

    #[test]
    fn an_x_post_title_unwraps_and_keeps_its_apostrophe() {
        let html = "<meta content=\"Uber Engineering en X: &quot;Designing MCP Gateway Uber's MCP Management Platform&quot; / X\" property=\"og:title\">";
        assert_eq!(
            page_title(html).unwrap(),
            "Designing MCP Gateway Uber's MCP Management Platform"
        );
    }

    #[test]
    fn a_title_drops_the_site_name_suffix_and_a_mislabeled_webp_is_sniffed() {
        let page = |title: &str, site: &str| {
            format!(
                "<head><title>{title}</title><meta property=\"og:site_name\" content=\"{site}\"></head>"
            )
        };
        assert_eq!(
            page_title(&page(
                "Spending your effort / claude.dev Blog",
                "claude.dev Blog"
            ))
            .unwrap(),
            "Spending your effort"
        );
        assert_eq!(
            page_title(&page(
                "OCE - The Open Agent Platform - OpenClaw Blog",
                "OpenClaw"
            ))
            .unwrap(),
            "OCE - The Open Agent Platform"
        );
        assert_eq!(
            page_title(&page("Opinion | Bill Gates Warns on A.I.", "NYTimes")).unwrap(),
            "Bill Gates Warns on A.I."
        );
        let webp = include_bytes!("../tests/capture_fixtures/tiny.webp");
        assert_eq!(sniff_image(webp), Some("webp"));
        assert_eq!(sniff_image(b"<html>"), None);
        let png = svg_to_png(
            b"<svg xmlns='http://www.w3.org/2000/svg' width='300' height='100'><rect width='300' height='100' fill='red'/></svg>",
        )
        .unwrap();
        let image = image::load_from_memory(&png).unwrap();
        assert_eq!((image.width(), image.height()), (2400, 800));
    }

    #[test]
    fn a_gif_becomes_a_png_of_its_first_frame() {
        let mut gif_bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut gif_bytes);
            let frame = image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 255]);
            encoder
                .encode_frame(image::Frame::new(frame.expect("sized")))
                .unwrap();
        }
        let image = image::load_from_memory(&to_png(&gif_bytes).expect("decodes"))
            .expect("a PNG")
            .into_rgba8();
        assert_eq!(&image.as_raw()[..8], &[255, 0, 0, 255, 0, 0, 255, 255]);
    }

    #[test]
    fn source_id_matches_existing_scheme() {
        assert_eq!(
            source_id(
                "Your agent needs a computer, not a container \u{2014} introducing @cloudflare/computer",
                "https://blog.cloudflare.com/cloudflare-computer"
            ),
            "your-agent-needs-a-computer-not-a-container-intr-4851b3c5"
        );
        assert_eq!(
            source_id(
                "The actor model in 10 minutes",
                "https://www.brianstorti.com/the-actor-model/"
            ),
            "the-actor-model-in-10-minutes-47394faa"
        );
    }

    #[test]
    fn gate_accepts_verbatim_and_rejects_paraphrase() {
        let html = "<html><body><p>The actor model is a conceptual model to deal with \
                    concurrent computation and it defines some general rules for how the \
                    system components should behave and interact with each other.</p></body></html>";
        let haystack = page_text(html);
        let verbatim = "# T\nByline\n\nThe actor model is a conceptual model to deal with \
                        concurrent computation and it defines some general rules for how the \
                        system components should behave and interact with each other.";
        assert!(fidelity_gate(verbatim, &haystack, &[], &[]).is_ok());
        let paraphrase = "# T\nByline\n\nThe actor model is a framework for concurrency that \
                          lays out rules describing the ways components of a system interact \
                          and communicate with one another over time.";
        assert!(fidelity_gate(paraphrase, &haystack, &[], &[]).is_err());
    }

    #[test]
    fn gate_rejects_a_reworded_paragraph_among_verbatim_ones() {
        let first = "The actor model is a conceptual model to deal with concurrent computation \
                     and it defines some general rules for how components behave.";
        let second = "Each actor owns private state and communicates only by sending messages \
                      to the mailboxes of other actors in the system.";
        let third = "Supervision trees restart failed actors so that one crash never takes the \
                     whole application down with it.";
        let html = format!("<html><body><p>{first}</p><p>{second}</p><p>{third}</p></body></html>");
        let haystack = page_text(&html);
        let exact = format!("# T\nByline\n\n{first}\n\n{second}\n\n{third}");
        assert!(fidelity_gate(&exact, &haystack, &[], &[]).is_ok());
        let reworded = format!(
            "# T\nByline\n\n{first}\n\nActors keep their own data hidden and talk to each \
             other purely through queued notes passed around the network.\n\n{third}"
        );
        assert!(fidelity_gate(&reworded, &haystack, &[], &[]).is_err());
    }

    #[test]
    fn meta_field_tolerates_colons_in_values() {
        let html = "<html><body><p>It covers dynamic Worker loading, node: imports, \
                    compatibility flags, and Wrangler configuration in celld.</p></body></html>";
        let reply = "# T\nByline\n\nIt covers dynamic Worker loading, node: imports, \
                     compatibility flags, and Wrangler configuration in celld.\n\n===META===\n\
                     synopsis: Covers dynamic Worker loading, node: imports, and flags.\n\
                     author:\npublished: 2026-08-01\n";
        let e = parse_reply(reply, &page_text(html), &[], &[]).unwrap();
        assert_eq!(
            e.synopsis,
            "Covers dynamic Worker loading, node: imports, and flags."
        );
        assert_eq!(e.author, "");
        assert_eq!(e.published, "2026-08-01");
    }

    #[test]
    fn gate_accepts_literal_asterisks_in_page_prose() {
        let html = "<html><body><p>The bucket credentials come from the <code>AWS_*</code> \
                    environment or from explicit managed credentials, which includes instance \
                    metadata and web identity tokens.</p></body></html>";
        let reply = "# T\nByline\n\nThe bucket credentials come from the `AWS_*` environment \
                     or from explicit managed credentials, which includes instance metadata \
                     and web identity tokens.";
        assert!(fidelity_gate(reply, &page_text(html), &[], &[]).is_ok());
    }

    #[test]
    fn gate_accepts_blockquoted_code_from_callouts() {
        let html = "<html><body><p>A note about timeouts follows here below:</p>\
                    <pre>try {\n\tconst event = await step.waitForEvent();\n} catch (e) {\n\tconsole.log(\"none\");\n}</pre></body></html>";
        let pres = pre_runs(html);
        let reply = "# T\nByline\n\n> A note about timeouts follows here below:\n>\n> ```js\n\
                     > try {\n> \tconst event = await step.waitForEvent();\n> } catch (e) {\n\
                     > \tconsole.log(\"none\");\n> }\n> ```";
        assert!(fidelity_gate(reply, &page_text(html), &pres, &[]).is_ok());
        let edited = reply.replace("console.log(\"none\")", "console.log(\"changed\")");
        assert!(fidelity_gate(&edited, &page_text(html), &pres, &[]).is_err());
    }

    #[test]
    fn gate_folds_footnote_brackets_and_link_arrows() {
        let html = "<html><body><p>Uses a TypeScript <a>type parameter \u{2197}</a> to type \
                    the return value, which must be set (up to 100 characters <sup>1</sup>) \
                    on the corresponding instance.</p></body></html>";
        let reply = "# T\nByline\n\nUses a TypeScript [type parameter](https://example.com) \
                     to type the return value, which must be set (up to 100 characters [1]) \
                     on the corresponding instance.";
        assert!(fidelity_gate(reply, &page_text(html), &[], &[]).is_ok());
    }

    #[test]
    fn gate_accepts_links_wrapped_across_lines() {
        let html = "<html><body><p>celld implements the Workers JS RPC system: named \
                    entrypoints on service bindings, and method calls on Durable Object \
                    stubs.</p></body></html>";
        let reply = "# T\nByline\n\ncelld implements the Workers [JS RPC\nsystem](https://example.com/rpc): named entrypoints on service bindings,\nand method calls on Durable Object stubs.";
        assert!(fidelity_gate(reply, &page_text(html), &[], &[]).is_ok());
    }

    #[test]
    fn gate_requires_exact_code_blocks() {
        let html = "<html><pre><span>let</span> x = 1;\nlet y = 2;</pre></html>";
        let pres = pre_runs(html);
        let exact = "# T\nB\n\n```js\nlet x = 1;\nlet y = 2;\n```";
        assert!(fidelity_gate(exact, &page_text(html), &pres, &[]).is_ok());
        let edited = "# T\nB\n\n```js\nlet x = 1;\nlet y = 3;\n```";
        assert!(fidelity_gate(edited, &page_text(html), &pres, &[]).is_err());
    }

    #[test]
    fn gate_reads_line_divided_code_without_line_numbers() {
        let line = |n: u8, body: &str| {
            format!("<div class=\"line\"><button>{n}</button><div>{body}</div></div>")
        };
        let html = format!(
            "<html><pre><code>{}{}{}</code></pre></html>",
            line(1, "<span>import</span> x"),
            line(2, "<span style=\"display:inline-block\">\n</span>"),
            line(3, "x()")
        );
        let pres = pre_runs(&html);
        let exact = "# T\nB\n\n```js\nimport x\n\nx()\n```";
        assert!(fidelity_gate(exact, &page_text(&html), &pres, &[]).is_ok());
    }

    #[test]
    fn gate_reads_expressive_code_lines_without_gutter() {
        let line = |n: u8, body: &str| {
            format!(
                "<div class=\"ec-line\"><div class=\"gutter\"><div class=\"ln\" aria-hidden=\"true\">{n}</div></div><div class=\"code\">{body}</div></div>"
            )
        };
        let html = format!(
            "<html><pre><code>{}{}{}</code></pre></html>",
            line(1, "<span>CONSTANT Locks</span>"),
            line(2, "\n"),
            line(3, "VARIABLE locks")
        );
        let pres = pre_runs(&html);
        let exact = "# T\nB\n\n```\nCONSTANT Locks\n\nVARIABLE locks\n```";
        assert!(fidelity_gate(exact, &page_text(&html), &pres, &[]).is_ok());
    }

    #[test]
    fn a_markdown_page_reads_as_html_titled_by_its_heading() {
        let html = markdown_as_html("> note\n\n# GLM-5.4\n\nSee [docs](https://x.y) & more.\n");
        assert!(html.contains("<title>GLM-5.4</title>"));
        assert!(html.contains("<a href=\"https://x.y\">docs</a>"));
        assert!(page_text(&html).contains("See docs & more."));
    }

    #[test]
    fn bare_fences_take_the_language_the_page_marks() {
        let html = r#"<pre data-language="ts"><code>const a = 1;</code></pre>
<div class="highlight highlight-source-python"><pre>print(1)</pre></div>
<pre class="shiki"><code>echo hi</code></pre>
<pre><code class="language-rust">fn x() {}</code></pre>
<pre><code class="lang-js">x &amp;&amp; y</code></pre>"#;
        let article = "```\nconst a = 1;\n```\n\n```\nprint(1)\n```\n\n```\necho hi\n```\n\n```sh\nfn x() {}\n```\n\n```\nx && y\n```\n";
        let labeled = "```ts\nconst a = 1;\n```\n\n```python\nprint(1)\n```\n\n```\necho hi\n```\n\n```sh\nfn x() {}\n```\n\n```js\nx && y\n```\n";
        assert_eq!(label_fences(article, html), labeled);
    }

    #[test]
    fn intake_key_is_replaced_in_place() {
        let toml = "[a]\nedition = \"x\"\n\n[intake]\n# note\nedition = \"013\"\n\n[b]\n";
        let out = set_intake_edition(toml, "014").unwrap();
        assert_eq!(
            out,
            "[a]\nedition = \"x\"\n\n[intake]\n# note\nedition = \"014\"\n\n[b]\n"
        );
        assert!(set_intake_edition("[a]\n", "014").is_err());
        let toml = "[intake]\neditions_note = \"x\"\nedition = \"013\" # current\nother = 1\n";
        assert_eq!(
            set_intake_edition(toml, "014").unwrap(),
            "[intake]\neditions_note = \"x\"\nedition = \"014\" # current\nother = 1\n"
        );
    }

    #[test]
    fn a_refreshed_entry_keeps_its_release_line() {
        let md = "# Sources\n\n## Old \u{2014} A\n\n- ID: `s-1`\n- Source: u\n- Captured: c\n- Release: queued for `006`\n\nold\n\n## Next\n\n- ID: `s-2`\n";
        let tags = vec![];
        let m = SourceMeta {
            sid: "s-1",
            title: "Old",
            author: "A",
            url: "u",
            site: "",
            captured_at: "c",
            published: "",
            tags: &tags,
            synopsis: "fresh",
        };
        let out = replace_sources_md_entry(md, &m).unwrap();
        assert!(out.contains("- Release: queued for `006`\n\nfresh\n\n## Next"));
        assert!(!out.contains("\nold\n"));
    }

    #[test]
    fn sources_md_gets_entry_and_count() {
        let md = "# Sources\n\n_Generated from source records. Do not edit by hand._\n\n\
                  _Collecting: `006` (2 queued)._\n\n## Old entry\n\n- ID: `x`\n";
        let entry = vec!["## New".to_string(), String::new(), "- ID: `y`".to_string()];
        let out = prepend_sources_md(md, &entry, "006", 3);
        assert!(out.contains("_Collecting: `006` (3 queued)._"));
        let new_pos = out.find("## New").unwrap();
        let old_pos = out.find("## Old entry").unwrap();
        assert!(new_pos < old_pos);
    }

    #[test]
    fn sources_md_shorter_than_its_header_still_takes_the_entry() {
        let entry = vec!["## New".to_string()];
        for md in ["", "# Sources\n"] {
            let out = prepend_sources_md(md, &entry, "006", 1);
            assert!(out.contains("_Collecting: `006` (1 queued)._"), "{out}");
            assert!(out.contains("## New"), "{out}");
        }
    }

    fn numbered_paragraph(tag: &str, words: usize) -> String {
        (0..words)
            .map(|i| format!("{tag}w{i}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn page_of(paragraphs: &[&str]) -> String {
        let body: String = paragraphs.iter().map(|p| format!("<p>{p}</p>")).collect();
        format!("<html><body>{body}</body></html>")
    }

    fn gate(reply: &str, page: &str) -> Result<()> {
        fidelity_gate(reply, &page_text(page), &[], &article_paragraphs(page))
    }

    #[test]
    fn gate_rejects_a_dropped_paragraph() {
        let (a, b, c) = (
            numbered_paragraph("a", 60),
            numbered_paragraph("b", 260),
            numbered_paragraph("c", 60),
        );
        let page = page_of(&[&a, &b, &c]);
        assert!(gate(&format!("# T\nByline\n\n{a}\n\n{b}\n\n{c}"), &page).is_ok());
        let err = gate(&format!("# T\nByline\n\n{a}\n\n{c}"), &page)
            .unwrap_err()
            .to_string();
        assert!(err.contains("260 consecutive page words"), "{err}");
        assert!(err.contains("starting 'bw0 bw1"), "{err}");
    }

    #[test]
    fn latex_page_reads_math_as_tex_and_drops_the_bibliography() {
        let html = r#"<p>soft <math alttext="B_{1}" display="inline"><mi>B</mi><annotation>B_{1}</annotation></math>.</p><section id="bib" class="ltx_bibliography"><li>Ref</li></section>"#;
        assert_eq!(latex_page(html), "<p>soft B_{1}.</p> ");
    }

    #[test]
    fn a_head_left_open_until_the_end_of_the_file_stops_at_the_body() {
        let html = "<html><head><title>T</title><script>x</script><body><p>Kept</p></body></head>";
        assert!(page_for_model(html).contains("<p>Kept</p>"));
    }

    #[test]
    fn a_plain_text_page_reads_as_escaped_paragraphs_titled_by_its_first_words() {
        let html =
            plain_as_html("=====\nThe <title>\n=====\n\n  x = <RANDOM>;\n  \nNext & last.\n");
        assert_eq!(page_title(&html).as_deref(), Some("The <title>"));
        assert!(page_text(&html).ends_with("===== x = <RANDOM>; Next & last."));
    }

    #[test]
    fn a_text_template_script_is_read_as_page_html() {
        let html = "<div class='post-content'><script type='text/template'><p>The post</p></script></div><script>var x;</script>";
        assert_eq!(page_text(&latex_page(html)), "The post");
    }

    #[test]
    fn katex_reads_as_its_tex_source_once() {
        let html = r#"<p>model <span class="katex"><span class="katex-mathml"><math><semantics><mi>θ</mi><annotation encoding="application/x-tex">\theta</annotation></semantics></math></span><span class="katex-html" aria-hidden="true"><span class="base"><span class="mord">θ</span></span></span></span> and</p><math display="block"><annotation encoding="application/x-tex">X</annotation></math>"#;
        assert_eq!(page_text(&latex_page(html)), r"model $\theta$ and $$X$$");
    }

    #[test]
    fn latex_footnotes_follow_their_paragraph() {
        let html = r#"<p>Before<span class="ltx_note ltx_role_footnote"><sup class="ltx_note_mark">1</sup><span class="ltx_note_outer"><span class="ltx_note_content"><sup class="ltx_note_mark">1</sup><span class="ltx_tag ltx_tag_note">1</span>The note.</span></span></span> after.</p><p>Next.</p>"#;
        assert_eq!(
            page_text(&latex_page(html)),
            "Before after. The note. Next."
        );
    }

    #[test]
    fn footnote_markers_leave_the_page_and_links_inside_code_stay_code() {
        let html = r##"<p>TLA+<sup id="fnref:tla"><a class="footnote-ref" href="#fn:tla">1</a></sup> finds races.</p>"##;
        assert_eq!(page_text(&print_page(html)), "TLA+ finds races.");
        let md = "`[](x)` is a [ton](https://w.org/a_(b)) here";
        assert_eq!(unlink(md), "`[](x)` is a ton here");
    }

    #[test]
    fn article_region_is_never_chrome() {
        let body = numbered_paragraph("a", 60);
        let html = format!(
            "<div class=\"share-wrap\"><article class=\"newsletter-post\"><p>{body}</p></article></div>"
        );
        assert_eq!(article_paragraphs(&html).len(), 1);
        let html = format!("<article><div class=\"share\"><p>{body}</p></div></article>");
        assert!(article_paragraphs(&html).is_empty());
    }

    #[test]
    fn gate_rejects_a_dropped_last_paragraph() {
        let (a, b, c) = (
            numbered_paragraph("a", 60),
            numbered_paragraph("b", 60),
            numbered_paragraph("c", 260),
        );
        let page = page_of(&[&a, &b, &c]);
        let err = gate(&format!("# T\nByline\n\n{a}\n\n{b}"), &page)
            .unwrap_err()
            .to_string();
        assert!(err.contains("260 page words at the end"), "{err}");
        assert!(err.contains("starting 'cw0 cw1"), "{err}");
    }

    #[test]
    fn gate_ignores_related_cards_and_author_bios() {
        let (a, b) = (numbered_paragraph("a", 120), numbered_paragraph("b", 260));
        let cards: String = (0..4)
            .map(|i| {
                format!(
                    "<div class=\"card\"><p>{}</p></div>",
                    numbered_paragraph(&format!("card{i}"), 60)
                )
            })
            .collect();
        let bios: String = (0..3)
            .map(|i| {
                format!(
                    "<div class=\"authors-grid\"><p>{}</p></div>",
                    numbered_paragraph(&format!("bio{i}"), 80)
                )
            })
            .collect();
        let page = format!(
            "<html><body><main><article><article><p>{a}</p><p>{b}</p></article>\
             <div class=\"Related-content\">{cards}</div></article>{bios}\
             <footer><p>{}</p></footer></main></body></html>",
            numbered_paragraph("legal", 250)
        );
        assert!(gate(&format!("# T\nByline\n\n{a}\n\n{b}"), &page).is_ok());
        let err = gate(&format!("# T\nByline\n\n{a}"), &page)
            .unwrap_err()
            .to_string();
        assert!(err.contains("260 page words at the end"), "{err}");
    }

    #[test]
    fn gate_rejects_dropped_first_paragraphs() {
        let (a, b, c) = (
            numbered_paragraph("a", 260),
            numbered_paragraph("b", 60),
            numbered_paragraph("c", 60),
        );
        let page = page_of(&[&a, &b, &c]);
        let err = gate(&format!("# T\nByline\n\n{b}\n\n{c}"), &page)
            .unwrap_err()
            .to_string();
        assert!(err.contains("260 page words at the start"), "{err}");
    }

    #[test]
    fn gate_accepts_a_lede_repeated_in_a_related_card() {
        let (a, b, c) = (
            numbered_paragraph("a", 60),
            numbered_paragraph("b", 60),
            numbered_paragraph("c", 60),
        );
        let page =
            format!("<html><body><p>{a}</p><p>{b}</p><p>{c}</p><p>Related: {a}</p></body></html>");
        assert!(gate(&format!("# T\nByline\n\n{a}\n\n{b}\n\n{c}"), &page).is_ok());
    }

    #[test]
    fn gate_rejects_swapped_paragraphs() {
        let (a, b, c) = (
            numbered_paragraph("a", 30),
            numbered_paragraph("b", 30),
            numbered_paragraph("c", 30),
        );
        let page = page_of(&[&a, &b, &c]);
        let swapped = format!("# T\nByline\n\n{b}\n\n{a}\n\n{c}");
        let err = fidelity_gate(&swapped, &page_text(&page), &[], &[])
            .unwrap_err()
            .to_string();
        assert!(err.contains("out of page order"), "{err}");
    }

    #[test]
    fn gate_reads_a_caption_repeated_across_tabs_once() {
        let (a, b, cap) = (
            numbered_paragraph("a", 90),
            numbered_paragraph("b", 90),
            numbered_paragraph("cap", 110),
        );
        let tabs = format!("<figure><figcaption>{cap}</figcaption></figure>").repeat(4);
        let page = format!("<html><body><p>{a}</p>{tabs}<p>{b}</p></body></html>");
        assert!(gate(&format!("# T\nByline\n\n{a}\n\n{cap}\n\n{b}"), &page).is_ok());
    }

    #[test]
    fn gate_accepts_a_page_with_short_in_body_chrome() {
        let (a, b) = (numbered_paragraph("a", 90), numbered_paragraph("b", 90));
        let page = format!(
            "<html><body><p>{a}</p><figure><figcaption>Figure 1 A caption the capture may drop</figcaption></figure>\
             <div>Share this article on Twitter Facebook LinkedIn or copy the link</div><p>{b}</p></body></html>"
        );
        let reply = format!("# T\nByline\n\n{a}\n\n{b}");
        assert!(gate(&reply, &page).is_ok());
    }

    #[test]
    fn gate_checks_a_lede_that_follows_the_title_directly() {
        let (a, b, c) = (
            numbered_paragraph("a", 150),
            numbered_paragraph("b", 260),
            numbered_paragraph("c", 150),
        );
        let page = page_of(&[&a, &b, &c]);
        assert!(gate(&format!("# T\n\n{a}\n\n{b}\n\n{c}"), &page).is_ok());
        let err = gate(&format!("# T\n\n{a}\n\n{c}"), &page)
            .unwrap_err()
            .to_string();
        assert!(err.contains("260 consecutive page words"), "{err}");
        let invented = a.replacen(
            "aw10 aw11 aw12",
            "aw10 and some words nobody wrote aw11 aw12",
            1,
        );
        let err = gate(&format!("# T\n\n{invented}\n\n{b}\n\n{c}"), &page)
            .unwrap_err()
            .to_string();
        assert!(err.contains("not verbatim"), "{err}");
    }
}
