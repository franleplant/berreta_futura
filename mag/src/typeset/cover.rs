use crate::cover::art::{art_zones, extreme_pixels, graded_art, luminance, refuse_edge_band};
use crate::cover::text::{cover_contributors, cover_date, cover_issue};
use crate::model::manifest::Edition;
use crate::typeset::content::{string_literal, File, Tree};
use crate::typeset::template;
use anyhow::{bail, ensure, Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder};
use serde_json::{json, Value};
use std::path::Path;
use typst::introspection::MetadataElem;
use typst::layout::{Frame, FrameItem, Point, Transform};
use typst::utils::Scalar;
use typst_layout::PagedDocument;
use typst_render::RenderOptions;

pub fn metadata_float(document: &PagedDocument, label: &str) -> Option<f64> {
    document
        .introspector()
        .elements()
        .all()
        .filter(|c| c.label().is_some_and(|l| l.resolve().as_str() == label))
        .find_map(|c| match c.to_packed::<MetadataElem>().map(|m| &m.value) {
            Some(typst::foundations::Value::Float(value)) => Some(*value),
            _ => None,
        })
}

pub fn screen_front(document: &PagedDocument, pixel_per_pt: f64) -> Result<tiny_skia::Pixmap> {
    let page = document
        .pages()
        .first()
        .context("the document has no cover page")?;
    Ok(typst_render::render(
        page,
        &RenderOptions {
            pixel_per_pt: Scalar::new(pixel_per_pt),
            render_bleed: false,
        },
    ))
}

fn unspined(frame: &mut typst::layout::Frame) {
    frame.retain(|item| match item {
        FrameItem::Group(group)
            if group
                .label
                .is_some_and(|l| l.resolve().as_str() == "mag-spine") =>
        {
            false
        }
        FrameItem::Group(group) => {
            unspined(&mut group.frame);
            true
        }
        _ => true,
    });
}

fn cover_preview_document(spec: &str, work: &Path) -> Result<PagedDocument> {
    let tree = Tree {
        files: vec![File {
            path: "main.typ".into(),
            source: format!("#import \"/template.typ\": *\n{spec}"),
        }],
        ..Tree::default()
    };
    let root = match super::style::current() {
        super::style::Style::Classic => template::ROOT_TYP,
        super::style::Style::Book => "#import \"/template.typ\": reader\n#show: reader.with(screen-front: true)\n#include \"/main.typ\"",
    };
    let world = super::world::Sources::new(&tree, template::template_typ(), root)?
        .allowing(&[work.to_path_buf()])?;
    let covers = template::document(&world)?;
    confine(&covers)?;
    Ok(covers)
}

pub fn reader_document(print: &PagedDocument, spec: &str, work: &Path) -> Result<PagedDocument> {
    if super::style::current() == super::style::Style::Classic {
        return Ok(print.clone());
    }
    let digital = cover_preview_document(spec, work)?;
    let front = digital.pages().first().context("missing digital cover")?;
    let mut pages: typst::ecow::EcoVec<typst_layout::Page> =
        print.pages().iter().cloned().collect();
    let [first, .., last] = pages.make_mut() else {
        bail!("print document has fewer than two covers");
    };
    first.frame = front.frame.clone();
    unspined(&mut last.frame);
    Ok(PagedDocument::new(pages, print.clone().info_mut().clone()))
}

pub fn confine(document: &PagedDocument) -> Result<()> {
    let pages = document.pages();
    for (number, page) in [(1, pages.first()), (pages.len(), pages.last())] {
        let page = page.context("the document has no cover page")?;
        let bounds = (page.frame.width().to_pt(), page.frame.height().to_pt());
        let mut boxes = vec![];
        ink(&page.frame, Transform::identity(), &mut boxes);
        for (index, (text, at)) in boxes.iter().enumerate() {
            ensure!(
                at[0] >= -0.5
                    && at[1] >= -0.5
                    && at[2] <= bounds.0 + 0.5
                    && at[3] <= bounds.1 + 0.5,
                "Cover page {number} text leaves the page: {text} at {at:?}"
            );
            for (other, to) in &boxes[index + 1..] {
                let across = at[2].min(to[2]) - at[0].max(to[0]);
                let down = at[3].min(to[3]) - at[1].max(to[1]);
                let least = (at[3] - at[1]).min(to[3] - to[1]);
                ensure!(
                    across <= 0.5 || down <= least / 3.0,
                    "Cover page {number} text overprints: {text} / {other}"
                );
            }
        }
    }
    Ok(())
}

fn ink(frame: &Frame, base: Transform, out: &mut Vec<(String, [f64; 4])>) {
    for (at, item) in frame.items() {
        let ts = base.pre_concat(Transform::translate(at.x, at.y));
        match item {
            FrameItem::Group(group) if group.clip.is_some() => {
                let inner = ts.pre_concat(group.transform);
                let size = group.frame.size();
                let corners = [(0.0, 0.0), (1.0, 1.0)]
                    .map(|(x, y)| Point::new(size.x * x, size.y * y).transform(inner));
                let mut clipped = vec![];
                ink(&group.frame, inner, &mut clipped);
                out.extend(clipped.into_iter().filter_map(|(text, at)| {
                    let kept = [
                        at[0].max(corners[0].x.to_pt()),
                        at[1].max(corners[0].y.to_pt()),
                        at[2].min(corners[1].x.to_pt()),
                        at[3].min(corners[1].y.to_pt()),
                    ];
                    (kept[0] < kept[2] && kept[1] < kept[3]).then_some((text, kept))
                }));
            }
            FrameItem::Group(group) => ink(&group.frame, ts.pre_concat(group.transform), out),
            FrameItem::Text(text) => {
                let (width, size) = (text.width(), text.size);
                let corners = [(0.0, -0.7), (1.0, -0.7), (0.0, 0.0), (1.0, 0.0)]
                    .map(|(x, y)| Point::new(width * x, size * y).transform(ts));
                let low = |f: fn(&Point) -> f64| corners.iter().map(f).fold(f64::MAX, f64::min);
                let high = |f: fn(&Point) -> f64| corners.iter().map(f).fold(f64::MIN, f64::max);
                out.push((
                    text.text.to_string(),
                    [
                        low(|p| p.x.to_pt()),
                        low(|p| p.y.to_pt()),
                        high(|p| p.x.to_pt()),
                        high(|p| p.y.to_pt()),
                    ],
                ));
            }
            _ => {}
        }
    }
}

pub const DESIGN_TOML: &str = "design/covers/canto-vivo/design.toml";
const BUILT_IN: &str = include_str!("../../../design/covers/canto-vivo/design.toml");
const PAGE: (f64, f64) = (419.527_559, 595.275_591);
const TABLES: [&str; 8] = [
    "color", "spine", "wordmark", "headline", "art", "deck", "footer", "back",
];

fn layout_defaults() -> [(&'static str, Value); 2] {
    [
        (
            "footer_caption",
            json!({"margin": 25.0, "wordmark_scale": 0.8, "wordmark_dy": 6.0, "title_size": 26.0}),
        ),
        (
            "honored_plate",
            json!({"margin": 17.0, "footer": 64.0, "wordmark_scale": 0.5, "title_size": 19.0}),
        ),
    ]
}

pub fn design(root: &Path) -> Result<Value> {
    let path = root.join(DESIGN_TOML);
    let text = match path.is_file() {
        true => {
            std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?
        }
        false => BUILT_IN.to_string(),
    };
    let parsed: toml::Value =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    let mut doc = serde_json::to_value(parsed)?;
    for table in TABLES {
        ensure!(
            doc.get(table).is_some_and(Value::is_object),
            "{DESIGN_TOML} has no [{table}] table"
        );
    }
    for (name, mut table) in layout_defaults() {
        if let Some(given) = doc.pointer(&format!("/layout/{name}")).cloned() {
            table.as_object_mut().into_iter().for_each(|defaults| {
                defaults.extend(given.as_object().cloned().unwrap_or_default());
            });
        }
        doc["layout"][name] = table;
    }
    if crate::typeset::style::current() == crate::typeset::style::Style::Book {
        doc["spine"]["wrap"] = json!(0.0);
    }
    Ok(doc)
}

fn number(design: &Value, pointer: &str) -> Result<f64> {
    design
        .pointer(pointer)
        .and_then(Value::as_f64)
        .with_context(|| format!("{DESIGN_TOML} {pointer} is not a number"))
}

fn text(design: &Value, pointer: &str) -> Result<String> {
    design
        .pointer(pointer)
        .and_then(Value::as_str)
        .map(str::to_string)
        .with_context(|| format!("{DESIGN_TOML} {pointer} is not a string"))
}

fn language_copy(edition: &Edition) -> ([&'static str; 2], &'static str, &'static str) {
    match edition.language.split('-').next() {
        Some("es") => (
            ["CICLO", "CERRADO"],
            "FIN",
            "Una antolog\u{ed}a independiente de textos que vale la pena conservar.",
        ),
        _ => (
            ["LOOP", "CLOSED"],
            "END",
            "An independent anthology of writing worth keeping.",
        ),
    }
}

fn channels(design: &Value, name: &str) -> Result<[f64; 3]> {
    let colour = text(design, &format!("/color/{name}"))?;
    let channel = |at: usize| {
        u8::from_str_radix(colour.get(at..at + 2).unwrap_or(""), 16)
            .map(|value| f64::from(value) / 255.0)
            .with_context(|| format!("cover colour {colour} is not #rrggbb"))
    };
    Ok([channel(1)?, channel(3)?, channel(5)?])
}

fn scrim_alpha(text: [f64; 3], scrim: [f64; 3], pixel: [f64; 3]) -> f64 {
    let ink = luminance(text);
    (0..=50)
        .map(|step| f64::from(step) / 50.0)
        .find(|alpha| {
            let ground = luminance([0, 1, 2].map(|c| alpha * scrim[c] + (1.0 - alpha) * pixel[c]));
            (ink.max(ground) + 0.05) / (ink.min(ground) + 0.05) >= 7.0
        })
        .unwrap_or(1.0)
}

fn scrim(design: &Value, art: &Path) -> Result<Value> {
    let wrap = number(design, "/spine/wrap")?;
    let margin = number(design, "/layout/footer_caption/margin")?;
    let title_top = PAGE.1 - 46.0 - number(design, "/layout/footer_caption/title_size")?;
    let width = PAGE.0 - wrap;
    let (top, _) = art_zones(art, width, PAGE.1)?;
    let area = [margin, title_top, width - margin, PAGE.1 - 18.0];
    let (darkest, brightest) = extreme_pixels(art, width, PAGE.1, area)?;
    let (paper, ink) = (channels(design, "paper")?, channels(design, "ink")?);
    let on_paper = scrim_alpha(ink, paper, darkest);
    let on_ink = scrim_alpha(paper, ink, brightest);
    let (fill, scrim, alpha) = match on_ink < on_paper {
        true => ("paper", "ink", on_ink),
        false => ("ink", "paper", on_paper),
    };
    let colour = |name| text(design, &format!("/color/{name}"));
    Ok(json!({
        "fill": colour(fill)?,
        "scrim": colour(scrim)?,
        "alpha": alpha,
        "top_gradient": top.stddev > 52.0 && top.mean < 150.0,
        "on_dark": top.mean < 118.0,
    }))
}

fn front(design: &Value, edition: &Edition, work: &Path) -> Result<Value> {
    let layout = edition
        .cover
        .layout
        .clone()
        .filter(|layout| !layout.is_empty())
        .unwrap_or_else(|| "framed".to_string());
    let (art, scrim) = match (edition.cover_art.as_deref(), layout.as_str()) {
        (Some(art), layout) => {
            ensure!(art.is_file(), "Cover art is missing: {}", art.display());
            refuse_edge_band(art)?;
            std::fs::create_dir_all(work)?;
            let graded = work.join("cover-art.jpg");
            std::fs::write(&graded, graded_art(art)?)?;
            let scrim = match layout {
                "footer_caption" => scrim(design, art)?,
                _ => Value::Null,
            };
            (
                json!(std::path::absolute(&graded)?.to_string_lossy()),
                scrim,
            )
        }
        (None, "framed") => (Value::Null, Value::Null),
        (None, _) => {
            bail!("Cover art is missing: the {layout} cover places art and the edition names none")
        }
    };
    Ok(json!({
        "layout": layout,
        "design": design,
        "art": art,
        "scrim": scrim,
        "text": front_text(edition),
    }))
}

fn front_text(edition: &Edition) -> Value {
    json!({
        "headline": edition.cover.headline.as_deref().unwrap_or(&edition.title),
        "date_line": cover_date(&edition.publication_date),
        "contributors": cover_contributors(edition),
        "issue": cover_issue(edition),
        "label": edition.cover.edition_label.as_deref().map(str::trim).filter(|l| !l.is_empty()),
        "label_style": edition.cover.label_style.as_deref().map(str::trim).filter(|l| !l.is_empty()),
    })
}

fn back(design: &Value, edition: &Edition) -> Value {
    let (mass, end, statement) = language_copy(edition);
    json!({
        "design": design,
        "text": {
            "mass": mass,
            "statement": edition.cover.back_text.as_deref().unwrap_or(statement).trim(),
            "slug": format!("{end} / {}", cover_date(&edition.publication_date)),
            "issue": cover_issue(edition),
            "headline": edition.cover.headline.as_deref().unwrap_or(&edition.title),
        },
    })
}

pub(crate) fn literal(value: &Value) -> String {
    match value {
        Value::Null => "none".to_string(),
        Value::String(text) => string_literal(text),
        Value::Array(items) if items.is_empty() => "()".to_string(),
        Value::Array(items) => format!(
            "({},)",
            items.iter().map(literal).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) if map.is_empty() => "(:)".to_string(),
        Value::Object(map) => format!(
            "({})",
            map.iter()
                .map(|(key, value)| format!("{}: {}", string_literal(key), literal(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other => other.to_string(),
    }
}

fn long_date(value: &str) -> String {
    const MONTHS: [&str; 12] = [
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
    let parts: Vec<usize> = value.split('-').filter_map(|p| p.parse().ok()).collect();
    match parts.as_slice() {
        [year, month @ 1..=12, day] => format!("{} {day}, {year}", MONTHS[month - 1]),
        _ => value.to_string(),
    }
}

fn credits(root: &Path, edition: &Edition) -> Value {
    let Ok(config) = crate::render::magazine_toml(root) else {
        return Value::Null;
    };
    let text = |table: &str, key: &str| {
        config
            .get(table)
            .and_then(|t| t.get(key))
            .and_then(toml::Value::as_str)
            .map(str::to_string)
    };
    let (Some(maker), Some(email), Some(base)) = (
        text("credits", "maker"),
        text("credits", "email"),
        text("site", "base_url"),
    ) else {
        return Value::Null;
    };
    let site = base
        .trim_start_matches("https://")
        .trim_end_matches('/')
        .to_string();
    json!({
        "maker": maker,
        "site": site.clone(),
        "issue_url": format!("{site}/{}", edition.id),
        "email": email,
        "title": edition.title,
        "deck": edition.subtitle,
        "issue": cover_issue(edition),
        "date": long_date(&edition.publication_date),
        "about": config.get("about"),
    })
}

pub fn source(root: &Path, edition: &Edition, work: &Path) -> Result<String> {
    let design = design(root)?;
    Ok(format!(
        "#cover-front({})\n#cover-back({})\n#credits({})\n",
        literal(&front(&design, edition, work)?),
        literal(&back(&design, edition)),
        literal(&credits(root, edition))
    ))
}

pub fn preview_key(root: &Path, edition: &Edition) -> Result<String> {
    crate::typeset::style::set(crate::typeset::style::Style::of(
        edition.format.typesetting.as_deref(),
    ));
    let design = design(root)?;
    Ok(json!({
        "layout": edition.cover.layout,
        "text": front_text(edition),
        "back": back(&design, edition),
        "credits": credits(root, edition),
        "design": design,
        "template": template::template_typ(),
        "root": template::ROOT_TYP,
        "code": [include_str!("cover.rs"), include_str!("../cover/art.rs")],
    })
    .to_string())
}

pub fn preview(root: &Path, edition: &Edition, work: &Path, width: f64) -> Result<Vec<u8>> {
    crate::typeset::style::set(crate::typeset::style::Style::of(
        edition.format.typesetting.as_deref(),
    ));
    let mut edition = edition.clone();
    if let Some(art) = edition.cover_art.as_deref() {
        if !art.extension().is_some_and(|e| e == "jpg" || e == "jpeg") {
            std::fs::create_dir_all(work)?;
            let printed = work.join("print-art.jpg");
            std::fs::write(&printed, super::art::jpeg_bytes(art)?)?;
            edition.cover_art = Some(printed);
        }
    }
    let document = cover_preview_document(&source(root, &edition, work)?, work)?;
    let page = document.pages().first().context("the cover has no page")?;
    let pixmap = screen_front(&document, width / page.frame.width().to_pt())?;
    let rgb: Vec<u8> = pixmap
        .data()
        .chunks_exact(4)
        .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
        .collect();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 88).write_image(
        &rgb,
        pixmap.width(),
        pixmap.height(),
        ExtendedColorType::Rgb8,
    )?;
    Ok(jpeg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::spec::Cover;
    use crate::typeset::content::{Emitted, File, Tree};
    use crate::typeset::runs;
    use crate::typeset::template::{self, ROOT_TYP, TEMPLATE_TYP};
    use crate::typeset::world::Sources;
    use std::path::PathBuf;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn art() -> PathBuf {
        root().join("mag/tests/cover_fixtures/cover-wildcard-sign-punched-v3.png")
    }

    fn edition(language: &str, layout: Option<&str>, cover_art: Option<PathBuf>) -> Edition {
        Edition {
            id: "010".into(),
            publication_name: "Berreta Futura".into(),
            issue_number: "010".into(),
            title: "The Speed Limit".into(),
            publication_date: "2026-09-13".into(),
            language: language.into(),
            locale: language.into(),
            cover: Cover {
                layout: layout.map(str::to_string),
                ..Cover::default()
            },
            cover_art,
            ..Edition::default()
        }
    }

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("mag-cover-{name}-{}", std::process::id()))
    }

    fn pages(edition: &Edition) -> Result<Vec<Vec<String>>> {
        let source = source(&root(), edition, &scratch("work"))?;
        let main = format!("#import \"/template.typ\": *\n{source}");
        let tree = Tree {
            files: vec![File {
                path: "main.typ".into(),
                source: main,
            }],
            figures: vec![Emitted {
                piece: "p".into(),
                id: "f".into(),
                hole: 0,
            }],
            ..Tree::default()
        };
        let document = template::document(&Sources::fixture(&tree, TEMPLATE_TYP, ROOT_TYP)?)?;
        confine(&document)?;
        Ok(runs::pages(&document)
            .into_iter()
            .map(|page| page.into_iter().map(|run| run.text).collect())
            .collect())
    }

    fn refusal(edition: &Edition) -> String {
        format!("{:#}", pages(edition).expect_err("the cover is refused"))
    }

    #[test]
    fn a_missing_design_toml_or_layout_table_takes_the_built_in_defaults() {
        let bare = scratch("no-design");
        let design = design(&bare).expect("the built-in design loads");
        assert_eq!(number(&design, "/art/top").expect("art"), 221.85);
        assert_eq!(text(&design, "/color/violet").expect("violet"), "#4b21c0");
        let partial = bare.join(DESIGN_TOML);
        std::fs::create_dir_all(partial.parent().expect("nested")).expect("temp dir");
        let text = std::fs::read_to_string(root().join(DESIGN_TOML)).expect("design.toml");
        let cut = text
            .find("[layout.footer_caption]")
            .expect("the layout tables");
        std::fs::write(
            &partial,
            format!("{}[layout.honored_plate]\nfooter = 60.0\n", &text[..cut]),
        )
        .expect("write");
        let design = super::design(&bare).expect("a partial design loads");
        let layout = &design["layout"];
        assert_eq!(layout["footer_caption"]["title_size"], 26.0);
        assert_eq!(layout["honored_plate"]["footer"], 60.0);
        assert_eq!(layout["honored_plate"]["margin"], 17.0);
        std::fs::remove_file(&partial).expect("clean up");
    }

    #[test]
    fn digital_covers_use_the_full_page_and_leave_the_print_wrap_intact() -> Result<()> {
        use crate::typeset::style::{scoped, Style};
        let _style = scoped(Style::Book);
        let work = scratch("screen");
        std::fs::create_dir_all(&work)?;
        let red = work.join("red.png");
        image::RgbImage::from_pixel(480, 680, image::Rgb([220, 30, 25])).save(&red)?;
        let mut issue = edition("en", Some("footer_caption"), Some(red));
        issue.format.typesetting = Some("book".into());
        let spec = source(&root(), &issue, &work)?;
        let tree = Tree {
            files: vec![File {
                path: "main.typ".into(),
                source: format!("#import \"/template.typ\": *\n{spec}"),
            }],
            ..Tree::default()
        };
        let print = template::document(&template::world_in(&tree, std::slice::from_ref(&work))?)?;
        let before = template::pdf(&print)?;
        let reader = reader_document(&print, &spec, &work)?;
        assert_eq!(print.pages().len(), reader.pages().len());
        let page = &reader.pages()[0];
        let image = typst_render::render(
            page,
            &RenderOptions {
                pixel_per_pt: Scalar::new(1.0),
                render_bleed: false,
            },
        );
        let pixel = image.pixel(1, image.height() / 2).unwrap();
        assert!(
            pixel.red() > 150 && pixel.green() < 100,
            "left edge: {pixel:?}"
        );
        assert_eq!(screen_front(&reader, 1.0)?.width(), image.width());
        let preview = image::load_from_memory(&preview(&root(), &issue, &work, 720.0)?)?;
        assert_eq!(preview.width(), 720);
        assert!(metadata_float(&print, "mag-cover-wrap").unwrap() > 0.0);
        assert_eq!(before, template::pdf(&print)?);
        Ok(())
    }

    #[test]
    fn every_layout_sets_both_covers_as_pages_of_the_reader_with_real_text() {
        for layout in ["framed", "footer_caption", "honored_plate"] {
            let pages = pages(&edition("en", Some(layout), Some(art()))).expect(layout);
            assert_eq!(pages.len(), 4, "{layout}");
            let front = pages[0].join("|");
            assert!(
                front.contains("THE SPEED LIMIT") || front.contains("SPEED"),
                "{layout}"
            );
            assert!(
                pages[0]
                    .iter()
                    .any(|run| run == "10" || run.starts_with("10 / "))
                    && front.contains("2026 09 13")
                    && !front.contains("ISSUE"),
                "{layout}"
            );
            assert!(
                pages[1].join(" ").contains("berreta.franleplant.com/") && pages[2].is_empty(),
                "{layout}"
            );
            let back = pages[3].join("|");
            assert!(
                back.contains("LOOP") && back.contains("END / 2026 09 13"),
                "{layout}"
            );
        }
    }

    #[test]
    fn a_roster_wider_than_the_cover_is_cut_to_one_line_inside_the_page() {
        let names = (1..40)
            .map(|n| format!("AUTHOR NUMBER {n}"))
            .collect::<Vec<_>>();
        for layout in ["footer_caption", "honored_plate"] {
            let mut long = edition("en", Some(layout), Some(art()));
            long.cover.deck = Some(names.join(" / "));
            let front = pages(&long).expect(layout)[0].join("|");
            assert!(front.contains("AUTHOR NUMBER 1 /"), "{layout}");
            assert!(!front.contains("AUTHOR NUMBER 39"), "{layout}");
        }
    }

    #[test]
    fn the_back_cover_carries_each_languages_copy() {
        let back = back_of("es-AR");
        assert_eq!(back["text"]["mass"], json!(["CICLO", "CERRADO"]));
        assert_eq!(back["text"]["slug"], "FIN / 2026 09 13");
        assert!(back["text"].get("identity").is_none());
        let english = back_of("en");
        assert_eq!(
            english["text"]["statement"],
            "An independent anthology of writing worth keeping."
        );
    }

    fn back_of(language: &str) -> Value {
        back(
            &design(&root()).expect("design"),
            &edition(language, None, None),
        )
    }

    #[test]
    fn a_footer_title_too_long_for_one_line_splits_in_two_and_keeps_every_name() {
        let names = (1..13)
            .map(|n| format!("AUTHOR {n}"))
            .collect::<Vec<_>>()
            .join(" / ");
        for (headline, lines) in [
            ("AI", 1),
            ("What We Talk About When We Talk About Agents", 2),
        ] {
            let mut cover = edition("en", Some("footer_caption"), Some(art()));
            cover.cover.headline = Some(headline.into());
            cover.cover.deck = Some(names.clone());
            let front = pages(&cover).expect(headline)[0].join("|");
            assert_eq!(
                front.contains("WHAT WE TALK ABOUT WHEN|WE TALK ABOUT AGENTS"),
                lines == 2,
                "{front}"
            );
            assert!(
                front.contains("AUTHOR 12") && !front.contains('\u{2026}'),
                "{front}"
            );
        }
    }

    #[test]
    fn cover_text_is_not_limited_to_win_ansi() {
        let mut polish = edition("en", Some("honored_plate"), Some(art()));
        polish.cover.headline = Some("\u{141}\u{f3}d\u{17a} \u{2192} \u{15a}wiat".into());
        let front = pages(&polish).expect("a non-WinAnsi title sets")[0].join("|");
        assert!(front.contains('\u{141}') && front.contains('\u{15a}'));
    }

    #[test]
    fn a_framed_cover_without_art_draws_the_placeholder_and_other_layouts_refuse() {
        assert_eq!(
            pages(&edition("es", Some("framed"), None))
                .expect("no art is fine")
                .len(),
            4
        );
        for layout in ["footer_caption", "honored_plate"] {
            let message = refusal(&edition("es", Some(layout), None));
            assert!(message.contains("Cover art is missing"), "{message}");
        }
    }

    #[test]
    fn an_unknown_layout_or_missing_art_file_is_refused() {
        assert!(
            refusal(&edition("en", Some("spread"), Some(art()))).contains(
                "Unknown cover layout 'spread': expected framed, footer_caption, or honored_plate"
            )
        );
        let absent = root().join("editions/010/art/does-not-exist.png");
        let message = refusal(&edition("en", Some("framed"), Some(absent.clone())));
        assert!(message.contains(&format!("Cover art is missing: {}", absent.display())));
    }

    #[test]
    fn titles_decks_and_headlines_that_cannot_fit_are_refused() {
        let stem = "The Speed Limit And Its Apostle";
        let mut plate = edition("en", Some("honored_plate"), Some(art()));
        plate.cover.headline = Some(format!("{stem}l"));
        pages(&plate).expect("the size floor still fits");
        plate.cover.headline = Some(format!("{stem}s"));
        assert!(refusal(&plate)
            .contains("Cover title cannot fit on one line: THE SPEED LIMIT AND ITS APOSTLES"));
        let mut framed = edition("en", Some("framed"), Some(art()));
        let deck = |count: usize| {
            (0..count)
                .map(|i| format!("CONTRIBUTOR NAME NUMBER {i} WITH EXTRA WORDS"))
                .collect::<Vec<_>>()
                .join(" / ")
        };
        framed.cover.deck = Some(deck(6));
        pages(&framed).expect("five wrapped lines fit");
        framed.cover.deck = Some(deck(7));
        assert!(refusal(&framed).contains("Cover deck cannot fit"));
        framed.cover.deck = None;
        framed.cover.headline = Some(
            "Antidisestablishmentarianism Floccinaucinihilipilification Pneumonoultramicroscopic Is"
                .into(),
        );
        pages(&framed).expect("three lines at the floor fit");
        framed.cover.headline = Some(
            "Antidisestablishmentarianism Floccinaucinihilipilification Pneumonoultramicroscopic As"
                .into(),
        );
        assert!(refusal(&framed).contains("Cover headline cannot fit"));
    }
}
