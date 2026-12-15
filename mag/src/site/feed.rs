use super::cards::{Deck, WebCard};
use super::html::{formats, prefix, Images, Issued, Page};
use super::SiteConfig;
use crate::model::doc::educate_reader_quotes;
use crate::util::escape_html;
use std::collections::BTreeMap;

struct Entry {
    updated: String,
    url: String,
    title: String,
    summary: String,
    html: String,
}

fn xml(value: &str) -> String {
    escape_html(value).replace('\'', "&apos;")
}

fn stamp(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match parts.as_slice() {
        [y, m, d] if y.len() == 4 && m.len() == 2 && d.len() == 2 => {
            format!("{y}-{m}-{d}T00:00:00Z")
        }
        _ => "1970-01-01T00:00:00Z".to_string(),
    }
}

fn issue_entry(base: &str, issued: &Issued, images: &Images) -> Entry {
    let dir = issued.dir();
    let url = format!("{base}/{dir}");
    let title = format!(
        "{}: {}",
        issued.issue_label(),
        educate_reader_quotes(&issued.edition.title)
    );
    let summary = educate_reader_quotes(&issued.edition.subtitle);
    let cover = issued.cover_image(images).map_or_else(String::new, |img| {
        format!("<p><img src=\"{base}/{img}\" alt=\"\"/></p>")
    });
    let items: String = issued
        .pieces
        .iter()
        .map(|piece| {
            let by = match piece.author.is_empty() {
                true => String::new(),
                false => format!(" ({})", escape_html(&educate_reader_quotes(&piece.author))),
            };
            format!(
                "<li><a href=\"{url}{}/\">{}{}</a></li>",
                escape_html(&piece.slug),
                escape_html(&educate_reader_quotes(&piece.title)),
                by
            )
        })
        .collect();
    let links: Vec<String> = formats(issued.assets)
        .into_iter()
        .map(|(kind, asset)| {
            format!(
                "<a href=\"{}?v={}\">{}</a>",
                escape_html(&asset.url),
                &asset.sha256[..8],
                kind.to_uppercase()
            )
        })
        .collect();
    let dl = match links.is_empty() {
        true => String::new(),
        false => format!("<p>{}</p>", links.join(" · ")),
    };
    Entry {
        updated: stamp(&issued.edition.publication_date),
        url,
        title,
        html: format!(
            "{cover}<p>{}</p><ol>{items}</ol>{dl}",
            escape_html(&summary)
        ),
        summary,
    }
}

fn card_entry(base: &str, language: &str, item: &WebCard, images: &Images) -> Entry {
    let url = format!("{base}/{}{}/", super::cards::path(language), item.slug);
    let c = &item.card;
    let title = format!("Model Card: {} ({})", c.name, c.lab);
    let costs: Vec<String> = c
        .cost
        .iter()
        .map(|p| format!("{} {}", p.label, p.value))
        .collect();
    let lead = c
        .traits
        .first()
        .map_or(c.type_line.kind.as_str(), String::as_str);
    let summary = match costs.is_empty() {
        true => lead.to_string(),
        false => format!("{lead} ({})", costs.join(", ")),
    };
    let img = images.get(&item.front).map_or_else(String::new, |image| {
        format!(
            "<p><img src=\"{base}/{}\" alt=\"{}\"/></p>",
            image.large(),
            escape_html(&c.name)
        )
    });
    let traits: String = c
        .traits
        .iter()
        .map(|t| format!("<li>{}</li>", escape_html(&educate_reader_quotes(t))))
        .collect();
    let mut notes = Vec::new();
    if let Some(s) = &c.strength {
        notes.push(format!("<strong>Strength:</strong> {}", escape_html(s)));
    }
    if let Some(w) = &c.weakness {
        notes.push(format!("<strong>Weakness:</strong> {}", escape_html(w)));
    }
    if let Some(b) = &c.benchmark {
        let score = b.score.as_deref().unwrap_or("");
        notes.push(format!(
            "<strong>{}:</strong> {}{}",
            escape_html(&b.name),
            escape_html(score),
            escape_html(&b.unit)
        ));
    }
    let meta = match notes.is_empty() {
        true => String::new(),
        false => format!("<p>{}</p>", notes.join(" · ")),
    };
    Entry {
        updated: stamp(&item.released),
        url,
        title,
        summary,
        html: format!("{img}<ul>{traits}</ul>{meta}"),
    }
}

fn render_entry(entry: &Entry) -> String {
    format!(
        "<entry>\n<title>{}</title>\n<link href=\"{}\"/>\n<id>{}</id>\n<updated>{}</updated>\n<summary>{}</summary>\n<content type=\"html\">{}</content>\n</entry>\n",
        xml(&entry.title),
        xml(&entry.url),
        xml(&entry.url),
        entry.updated,
        xml(&entry.summary),
        xml(&entry.html)
    )
}

pub fn atom(
    language: &str,
    (site, name, subtitle): (&SiteConfig, &str, &str),
    issued: &[&Issued],
    deck: &Deck,
    images: &Images,
) -> (String, String) {
    let base = site.base_url.trim_end_matches('/');
    let own = prefix(language);
    let path = format!("{own}feed.xml");
    let mut entries: Vec<Entry> = issued
        .iter()
        .map(|one| issue_entry(base, one, images))
        .chain(
            deck.cards
                .iter()
                .map(|card| card_entry(base, language, card, images)),
        )
        .collect();
    entries.sort_by(|a, b| (&b.updated, &b.url).cmp(&(&a.updated, &a.url)));
    entries.truncate(40);
    let updated = entries
        .first()
        .map_or("1970-01-01T00:00:00Z", |e| e.updated.as_str());
    let body: String = entries.iter().map(render_entry).collect();
    let doc = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n<title>{}</title>\n<subtitle>{}</subtitle>\n<id>{base}/{own}</id>\n<link rel=\"alternate\" type=\"text/html\" href=\"{base}/{own}\"/>\n<link rel=\"self\" type=\"application/atom+xml\" href=\"{base}/{path}\"/>\n<updated>{updated}</updated>\n{body}</feed>\n",
        xml(name),
        xml(&educate_reader_quotes(subtitle)),
    );
    (path, doc)
}

pub fn sitemap(site: &SiteConfig, pages: &[Page]) -> (String, String) {
    let base = site.base_url.trim_end_matches('/');
    let urls: BTreeMap<_, _> = pages
        .iter()
        .filter(|page| page.indexable())
        .map(|page| (format!("{base}/{}", page.path), page))
        .collect();
    let rows: String = urls
        .into_iter()
        .map(|(url, page)| {
            let image = page
                .image
                .as_ref()
                .filter(|path| page.body.contains(path.as_str()))
                .map(|path| {
                    format!(
                        "<image:image><image:loc>{}</image:loc></image:image>",
                        xml(&format!("{base}/{path}"))
                    )
                })
                .unwrap_or_default();
            format!("<url><loc>{}</loc>{image}</url>\n", xml(&url))
        })
        .collect();
    (
        "sitemap.xml".to_string(),
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\">\n{rows}</urlset>\n"
        ),
    )
}

pub fn robots(site: &SiteConfig) -> (String, String) {
    let base = site.base_url.trim_end_matches('/');
    (
        "robots.txt".to_string(),
        format!("User-agent: *\nAllow: /\nSitemap: {base}/sitemap.xml\n"),
    )
}

#[cfg(test)]
mod tests {
    use super::{robots, sitemap, stamp, Page, SiteConfig};

    #[test]
    fn sitemap_and_robots_list_canonical_urls_deterministically() {
        let site = SiteConfig {
            base_url: "https://berreta.franleplant.com/".into(),
            editions: Vec::new(),
            home: None,
            google_site_verification: None,
            repo: "franleplant/berreta_futura".into(),
        };
        let pages = vec![
            Page {
                path: "cards/".into(),
                language: "en".into(),
                title: "Cards".into(),
                description: String::new(),
                image: None,
                alternate: None,
                schema: serde_json::Value::Null,
                layout: super::super::html::Layout::Cards,
                body: String::new(),
            },
            Page {
                path: String::new(),
                language: "en".into(),
                title: "Home".into(),
                description: String::new(),
                image: None,
                alternate: None,
                schema: serde_json::Value::Null,
                layout: super::super::html::Layout::Home,
                body: String::new(),
            },
        ];
        let (_, sm) = sitemap(&site, &pages);
        let home = sm
            .find("<loc>https://berreta.franleplant.com/</loc>")
            .unwrap();
        let cards = sm
            .find("<loc>https://berreta.franleplant.com/cards/</loc>")
            .unwrap();
        assert!(home < cards);
        let (_, rb) = robots(&site);
        assert!(rb.contains("Sitemap: https://berreta.franleplant.com/sitemap.xml"));
        assert_eq!(stamp("2026-11-18"), "2026-11-18T00:00:00Z");
        assert_eq!(stamp("draft"), "1970-01-01T00:00:00Z");
    }
}
