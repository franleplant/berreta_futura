use super::front::label;
use super::topics::Guide;
use super::{
    educate_reader_quotes, formats, prefix, reader_text, reading, Block, ExtractStyle, Issued,
    Piece,
};
use crate::site::cards::{pricing, Deck};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn link(title: &str, url: &str) -> String {
    let text = title
        .replace('\\', "\\\\")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace(['\r', '\n'], " ");
    let href = url
        .replace(' ', "%20")
        .replace('(', "%28")
        .replace(')', "%29");
    format!("[{text}]({href})")
}

fn references(piece: &Piece, url: &str, lang: &str) -> String {
    let Some(article) = piece.article else {
        return String::new();
    };
    let mut out = String::new();
    if !article.key_ideas.is_empty() {
        out += &format!("\n## {}\n\n", super::ui(lang, "key_ideas"));
        for idea in &article.key_ideas {
            out += &format!("- {idea}\n");
        }
    }
    for f in &article.figures {
        let anchor = format!("{url}#figure-{}", f.id);
        let title = if f.caption.is_empty() {
            &f.alt_text
        } else {
            &f.caption
        };
        out += &format!(
            "\n{} · {}\n",
            super::ui(lang, "figure"),
            link(title, &anchor)
        );
    }
    for e in &article.extracts {
        let anchor = format!("{url}#extract-{}", e.id);
        out += &format!(
            "\n{} · {}\n\n",
            super::ui(lang, "verbatim"),
            link(&e.caption, &anchor)
        );
        let mark = match e.style {
            ExtractStyle::Code => "    ",
            ExtractStyle::Quote => "> ",
        };
        for line in e.text.lines() {
            if !line.is_empty() {
                out += mark;
                out += line;
            }
            out.push('\n');
        }
    }
    if !article.sources.is_empty() {
        out += &format!(
            "\n## {}\n\n",
            label(lang, "Original sources", "Fuentes originales")
        );
        for source in &article.sources {
            out += &format!("- {}", link(&source.title, &source.url));
            if let Some(iso) = source.published_at.as_deref().filter(|v| !v.is_empty()) {
                out += &format!(" · {iso}");
            }
            out.push('\n');
        }
    }
    out
}

fn story(issue: &Issued, piece: &Piece, base: &str) -> String {
    let edition = issue.edition;
    let lang = &edition.language;
    let parent = format!("{base}/{}", issue.dir());
    let url = format!("{parent}{}/", piece.slug);
    let mut byline = vec![
        edition.publication_name.as_str(),
        &edition.publication_date,
        &piece.label,
        &piece.author,
    ];
    byline.retain(|s| !s.is_empty());
    let mut text = format!(
        "# {}\n\n{}\n\n{} · {}\n\n",
        educate_reader_quotes(&piece.title),
        byline.join(" · "),
        link(label(lang, "Article", "Artículo"), &url),
        link(&issue.issue_label(), &format!("{parent}index.md"))
    );
    let mut outline = reading::Outline::default();
    for block in &piece.document.blocks {
        if let Block::Heading { children, .. } = block {
            let heading = reader_text(children);
            let id = outline.id(&heading);
            text += &format!("- {}\n", link(&heading, &format!("{url}#{id}")));
        }
    }
    if !text.ends_with("\n\n") {
        text.push('\n');
    }
    text += &format!("{}\n", piece.markdown.trim_matches(['\r', '\n']));
    text + &references(piece, &url, lang)
}

fn issue_page(issue: &Issued, base: &str) -> String {
    let edition = issue.edition;
    let url = format!("{base}/{}", issue.dir());
    let mut text = format!(
        "# {} · {}\n\n{} · {}\n\n{}\n\n",
        issue.issue_label(),
        edition.title,
        link(&edition.publication_name, &url),
        edition.publication_date,
        edition.subtitle
    );
    for piece in &issue.pieces {
        let story = link(&piece.title, &format!("{url}{}/index.md", piece.slug));
        let row = [story.as_str(), &piece.author, &piece.label]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();
        text += &format!("- {}\n", row.join(" · "));
    }
    let downloads = formats(issue.assets);
    if !downloads.is_empty() {
        text += &format!("\n## {}\n\n", super::say(&edition.language, "get"));
        for (kind, asset) in downloads {
            text += &format!("- {}\n", link(&kind.to_uppercase(), &asset.download_url()));
        }
    }
    text
}

fn catalog(issue: &Issued, base: &str) -> Value {
    let url = format!("{base}/{}", issue.dir());
    let articles: Vec<_> = issue.pieces.iter().map(|piece| {
        let url = format!("{url}{}/",piece.slug);
        json!({"title":educate_reader_quotes(&piece.title),"byline":piece.author,"format":piece.label,
            "url":url,"markdown":format!("{url}index.md")})
    }).collect();
    json!({"issue":issue.edition.issue_number,"title":issue.edition.title,
        "published":issue.edition.publication_date,"url":url,"markdown":format!("{url}index.md"),"articles":articles})
}

fn guide_page(
    guide: &Guide,
    titles: &BTreeMap<String, &str>,
    base: &str,
    answers: &mut Vec<Value>,
) -> String {
    let url = format!("{base}/{}", guide.path());
    let mut text = format!(
        "# {}\n\n{}\n\n[Reading guide]({url})\n",
        guide.title, guide.dek
    );
    for part in &guide.sections {
        let anchor = format!("{url}#{}", part.anchor);
        let question = educate_reader_quotes(&part.question);
        let answer = educate_reader_quotes(&part.answer);
        text += &format!("\n## {}\n\n{answer}\n\n", link(&question, &anchor));
        let citations = part.read.each_ref().map(|path| {
            let title = titles[path];
            let url = format!("{base}/{path}");
            text += &format!("- {} · [Markdown]({url}index.md)\n", link(title, &url));
            url
        });
        answers.push(
            json!({"guide":guide.title,"question":question,"answer":answer,
            "url":anchor,"citations":citations}),
        );
    }
    text
}

pub(super) fn files(
    base: &str,
    issues: &[&Issued],
    guides: &[Guide],
    deck: &Deck,
) -> Vec<(String, String)> {
    let latest = issues[0];
    let lang = &latest.edition.language;
    let own = prefix(lang);
    let root = format!("{base}/{own}");
    let name = &latest.edition.publication_name;
    let mut files = Vec::new();
    let mut titles = BTreeMap::new();
    let mut archive = format!(
        "# {name} · {}\n\n[Archive]({root}archive/) · [Catalog]({root}catalog.json)\n\n",
        super::say(lang, "issues")
    );
    for issue in issues {
        let dir = issue.dir();
        archive += &format!(
            "- {} · {} · {}\n",
            link(
                &format!("{} · {}", issue.issue_label(), issue.edition.title),
                &format!("{base}/{dir}index.md")
            ),
            issue.edition.publication_date,
            issue.subtitle()
        );
        files.push((format!("{dir}index.md"), issue_page(issue, base)));
        for piece in &issue.pieces {
            let path = format!("{dir}{}/", piece.slug);
            titles.insert(path.clone(), piece.title.as_str());
            files.push((format!("{path}index.md"), story(issue, piece, base)));
        }
    }
    files.push((format!("{own}archive/index.md"), archive));
    let catalog: Vec<_> = issues.iter().map(|i| catalog(i, base)).collect();
    files.push((
        format!("{own}catalog.json"),
        format!("{:#}", Value::Array(catalog)),
    ));
    let mut directory = format!("# {name}\n\n> {}. {} issues and {} stories.\n\n\
Articles include edited and condensed versions of original writing. Verbatim pieces retain the original wording. Cite the article or section URL for the magazine version. Follow the source links for primary evidence. The byline date is the issue date. Dates beside original sources refer to those publications.\n\n\
Append `index.md` to an issue, article or reading guide URL ending in a slash to read Markdown. For a full-text search, match `t` (title), `a` (byline) or `x` (text) and resolve `u` against {root}.\n\n\
## Magazine\n\n\
- [Latest issue · {} · {}]({base}/{}index.md)\n\
- [All issues with summaries]({root}archive/index.md)\n\
- [Article catalog by issue, date, title, byline and format]({root}catalog.json)\n\
- [Editorial process and contact]({root}about/)\n",super::say(lang,"tagline"),issues.len(),titles.len(),latest.issue_label(),latest.edition.title,latest.dir());
    if !guides.is_empty() {
        let mut answers = Vec::new();
        directory += "\n## Reading guides\n\n";
        for guide in guides {
            let path = format!("{}index.md", guide.path());
            directory += &format!("- {}\n", link(&guide.title, &format!("{base}/{path}")));
            files.push((path, guide_page(guide, &titles, base, &mut answers)));
        }
        directory += &format!(
            "- [All questions, answers, section URLs and citations]({root}guides/answers.json)\n"
        );
        files.push((
            "guides/answers.json".into(),
            format!("{:#}", Value::Array(answers)),
        ));
    }
    if !deck.cards.is_empty() {
        directory += &format!("\n## AI models\n\nPrices reflect the release date. A null rate means no price was recorded.\n\n- [Model cards and original announcements]({root}cards/)\n- [Model details and release prices in USD per million tokens]({root}cards/models.json)\n");
        if lang == "en" {
            directory += &format!(
                "- [Compare release prices and estimate token costs]({root}model-pricing/)\n"
            );
        }
        files.push((
            format!("{own}cards/models.json"),
            format!("{:#}", pricing::models(deck, &root)),
        ));
    }
    directory += &format!("\n## Optional\n\n- [Atom feed of issues and model cards]({root}feed.xml)\n- [Sitemap of canonical pages]({base}/sitemap.xml)\n- [Full-text search index]({root}search-index.json)\n");
    files.push((format!("{own}llms.txt"), directory));
    files
}
