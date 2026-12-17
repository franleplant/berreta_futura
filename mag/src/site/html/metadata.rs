use super::{
    educate_reader_quotes, escape_html, formats, mime, piece_text, prefix, Issued, Layout, Page,
    Piece,
};
use serde_json::{json, Value};

fn author(name: &str) -> Value {
    let kind = match name {
        "Anthropic"
        | "Anthropic Institute"
        | "Brown PLT"
        | "Claude Code Docs"
        | "Claude Platform Docs"
        | "Cloudflare"
        | "Cognition"
        | "Cursor"
        | "DeepSeek-AI"
        | "Google Cloud Tech"
        | "GraphQL TSC"
        | "Localhost Research"
        | "Meta"
        | "Meta AI Research"
        | "OpenAI"
        | "PWN Research"
        | "PufferAI"
        | "Recursive"
        | "Snap Engineering"
        | "SpaceXAI"
        | "Stay SaaSy"
        | "The Editors"
        | "Thinking Machines Lab"
        | "Uber Engineering"
        | "Warp"
        | "Z.ai"
        | "celld"
        | "formalverification.fail"
        | "the source control team" => "Organization",
        _ => "Person",
    };
    json!({"@type":kind, "name":educate_reader_quotes(name)})
}

fn authors(byline: &str) -> Vec<Value> {
    if byline == "Yap, Bing Yu and Sun, Justin" {
        return byline.split(" and ").map(author).collect();
    }
    byline
        .trim_end_matches(" et al.")
        .trim_end_matches(',')
        .replace(", and ", ", ")
        .replace(" and ", ", ")
        .replace(" & ", ", ")
        .split(", ")
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "MD")
        .map(author)
        .collect()
}

fn issue_reference(issued: &Issued) -> Value {
    json!({
        "@type": "PublicationIssue",
        "issueNumber": issued.edition.issue_number,
        "name": format!("{} · {}", issued.issue_label(), educate_reader_quotes(&issued.edition.title)),
        "datePublished": issued.edition.publication_date,
        "isPartOf": {"@type":"Periodical", "name":issued.edition.publication_name}
    })
}

pub(super) fn issue(issued: &Issued, base: &str) -> Value {
    let mut data = issue_reference(issued);
    data["hasPart"] = issued
        .pieces
        .iter()
        .map(|p| {
            json!({"@type":"Article","@id":format!("{base}/{}{}/",issued.dir(),p.slug),
            "headline":educate_reader_quotes(&p.title)})
        })
        .collect();
    let downloads = formats(issued.assets);
    if !downloads.is_empty() {
        data["encoding"] = downloads.iter().map(|(kind,asset)| {
            json!({"@type":"MediaObject","encodingFormat":mime(kind),"contentUrl":asset.download_url()})
        }).collect();
    }
    data
}

pub(super) fn article(issued: &Issued, piece: &Piece) -> Value {
    let mut data = json!({
        "@type": "Article",
        "headline": educate_reader_quotes(&piece.title),
        "datePublished": issued.edition.publication_date,
        "wordCount": piece_text(piece).split_whitespace().count(),
        "isPartOf": issue_reference(issued)
    });
    if !piece.label.is_empty() {
        data["genre"] = json!(piece.label);
    }
    if !piece.author.is_empty() {
        data["author"] = json!(authors(&piece.author));
    }
    if let Some(article) = piece.article {
        if article.sources.len() > 1 {
            data["isBasedOn"] = article.sources.iter().map(|s| json!(s.url)).collect();
        } else if let Some(url) = article.source_url() {
            data["isBasedOn"] = json!(url);
        }
    }
    data
}

fn parent_url(url: &str) -> String {
    let dir = url.trim_end_matches('/').rsplit_once('/').unwrap().0;
    format!("{dir}/")
}

fn breadcrumb(page: &Page, base: &str, name: &str, url: &str) -> Value {
    let home = format!("{base}/{}", prefix(&page.language));
    let mut items = vec![json!({"@type":"ListItem","position":1,"name":name,"item":home})];
    let parent = match page.layout {
        Layout::Reader => page.schema["isPartOf"]["name"].as_str().map(str::to_string),
        Layout::Card => Some(crate::site::cards::label(&page.language).to_string()),
        Layout::Topic => Some("Reading guides".to_string()),
        _ => None,
    };
    if let Some(title) = parent {
        items.push(json!({"@type":"ListItem","position":2,"name":title,"item":parent_url(url)}));
    }
    let title = page
        .title
        .strip_suffix(&format!(" · {name}"))
        .unwrap_or(&page.title);
    items.push(json!({"@type":"ListItem","position":items.len()+1,"name":title,"item":url}));
    json!({"@type":"BreadcrumbList","itemListElement":items})
}

fn script(data: &Value) -> String {
    let safe = data.to_string().replace('<', r"\u003c");
    format!(r#"<script type="application/ld+json">{safe}</script>"#)
}

fn structured(page: &Page, base: &str, name: &str, url: &str) -> String {
    let mut entity = page.schema.clone();
    entity["@id"] = json!(url);
    entity["url"] = json!(url);
    entity["isAccessibleForFree"] = json!(true);
    entity["inLanguage"] = json!(page.language);
    entity["description"] = json!(page.description);
    entity["publisher"] = json!({
        "@type":"Organization","@id":format!("{base}/#publisher"), "name":name,
        "url":format!("{base}/"), "logo":format!("{base}/apple-touch-icon.png")
    });
    if let Some(image) = &page.image {
        entity["image"] = json!(format!("{base}/{image}"));
    }
    if page.layout == Layout::Home {
        entity["name"] = json!(name);
        entity["about"] =
            json!({"@type":"Periodical","@id":format!("{base}/#periodical"),"name":name});
    } else if page.layout == Layout::Reader {
        entity["mainEntityOfPage"] = json!(url);
        entity["isPartOf"]["@id"] = json!(parent_url(url));
        entity["isPartOf"]["isPartOf"]["@id"] = json!(format!("{base}/#periodical"));
    } else if page.layout == Layout::Issue {
        entity["isPartOf"]["@id"] = json!(format!("{base}/#periodical"));
    } else if entity.get("name").is_none() {
        entity["name"] = json!(page.title);
    }
    let mut graph = vec![entity];
    if page.layout != Layout::Home {
        graph.push(breadcrumb(page, base, name, url));
    }
    script(&json!({"@context":"https://schema.org","@graph":graph}))
}

impl Page {
    pub(in crate::site) fn indexable(&self) -> bool {
        !matches!(self.layout, Layout::Search | Layout::Missing)
    }

    pub(super) fn has_markdown(&self) -> bool {
        matches!(
            self.layout,
            Layout::Archive | Layout::Issue | Layout::Reader | Layout::Topic
        )
    }
}

pub(super) fn head(page: &Page, base: &str, name: &str) -> Vec<String> {
    let url = format!("{base}/{}", page.path);
    let title = escape_html(&page.title);
    let desc = escape_html(&page.description);
    let mut head = vec![
        format!("<title>{title}</title>"),
        format!(r#"<meta name="description" content="{desc}">"#),
    ];
    if !page.indexable() {
        head.push(r#"<meta name="robots" content="noindex,follow">"#.to_string());
        return head;
    }
    let image = page.image.as_deref().unwrap_or("og.png");
    let kind = if page.layout == Layout::Reader {
        "article"
    } else {
        "website"
    };
    head.extend([
        format!(r#"<link rel="canonical" href="{url}">"#),
        r#"<meta name="robots" content="max-image-preview:large">"#.to_string(),
        format!(
            r#"<meta property="og:site_name" content="{}">"#,
            escape_html(name)
        ),
        format!(r#"<meta property="og:title" content="{title}">"#),
        format!(r#"<meta property="og:description" content="{desc}">"#),
        format!(r#"<meta property="og:url" content="{url}">"#),
        format!(r#"<meta property="og:type" content="{kind}">"#),
        format!(r#"<meta property="og:image" content="{base}/{image}">"#),
        r#"<meta name="twitter:card" content="summary_large_image">"#.to_string(),
        structured(page, base, name, &url),
    ]);
    head.push(format!(
        r#"<link rel="help" type="text/plain" title="For agents" href="{base}/{}llms.txt">"#,
        prefix(&page.language)
    ));
    if page.has_markdown() {
        head.push(format!(
            r#"<link rel="alternate" type="text/markdown" title="Markdown" href="{url}index.md">"#
        ));
    }
    if page.alternate.is_some() {
        head.push(format!(
            r#"<link rel="alternate" hreflang="{}" href="{url}">"#,
            page.language
        ));
    }
    head
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_in_the_head_cannot_close_the_script_tag() {
        let value = json!({"headline":"</script><script>alert('X')</script> & \"quote\""});
        let html = script(&value);
        assert_eq!(html.matches("</script>").count(), 1);
        let body = html
            .split_once('>')
            .unwrap()
            .1
            .trim_end_matches("</script>");
        assert_eq!(serde_json::from_str::<Value>(body).unwrap(), value);
    }

    #[test]
    fn bylines_keep_people_and_institutions_separate() {
        let list = authors("Sam Altman, Greg Brockman, and OpenAI");
        assert_eq!(list.len(), 3);
        assert_eq!(list[0]["@type"], "Person");
        assert_eq!(list[2]["@type"], "Organization");
        assert_eq!(authors("Lance Martin, Jake Eaton, et al.").len(), 2);
    }
}
