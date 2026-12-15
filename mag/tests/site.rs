use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn build(out: &Path) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_mag"))
        .args(["site", "--out"])
        .arg(out)
        .current_dir(repository())
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

fn files(dir: &Path, root: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        match path.is_dir() {
            true => files(&path, root, out),
            false => {
                let key = path.strip_prefix(root).unwrap().display().to_string();
                out.insert(key, std::fs::read(&path).unwrap());
            }
        }
    }
}

#[test]
fn the_site_is_built_from_the_newest_tracked_run_with_every_page_and_the_same_bytes_twice() {
    let base = std::env::temp_dir().join(format!("mag-site-{}", std::process::id()));
    let (first, second) = (base.join("a"), base.join("b"));
    let live = repository().join(".magazine/site");
    let existed = live.exists();
    let log = build(&first);
    assert!(
        existed || !live.exists(),
        "the site build wrote into the live .magazine/site"
    );
    build(&second);
    let run = log
        .lines()
        .find_map(|line| line.strip_prefix("content: "))
        .expect("the site names the run it read");
    let tracked = Command::new("git")
        .args(["ls-files", "--", run])
        .current_dir(repository())
        .output()
        .unwrap()
        .stdout;
    assert!(!tracked.is_empty(), "{run} is not tracked by git");
    let (mut a, mut b) = (BTreeMap::new(), BTreeMap::new());
    files(&first, &first, &mut a);
    files(&second, &second, &mut b);
    assert!(a == b, "two builds from the same inputs differ");
    let mut committed = BTreeMap::new();
    files(
        &repository().join("site"),
        &repository().join("site"),
        &mut committed,
    );
    let stale: Vec<_> = a
        .keys()
        .chain(committed.keys())
        .filter(|k| a.get(*k) != committed.get(*k))
        .collect();
    assert!(
        stale.is_empty(),
        "site/ is out of date, run mag site: {stale:?}"
    );
    let edition = std::fs::read_to_string(repository().join("editions/011/edition.yaml")).unwrap();
    let yaml: serde_norway::Value = serde_norway::from_str(&edition).unwrap();
    for article in yaml["articles"].as_sequence().unwrap() {
        let page = format!("011/{}/index.html", article["id"].as_str().unwrap());
        assert!(a.contains_key(&page), "missing {page}");
    }
    check_layouts(&a);
    check_search(&a);
    let config = std::fs::read_to_string(repository().join("magazine.toml")).unwrap();
    let newest = config
        .lines()
        .find_map(|l| l.strip_prefix("editions = [\""))
        .and_then(|rest| rest.split('"').next())
        .unwrap();
    check_archive(&a, &config);
    check_discovery(&a, &config);
    let publish =
        std::fs::read_to_string(repository().join(format!("editions/{newest}/publish.yaml")))
            .unwrap();
    let publish: serde_norway::Value = serde_norway::from_str(&publish).unwrap();
    let pdf = publish["en"]["pdf"]["url"].as_str().unwrap();
    assert!(String::from_utf8_lossy(&a["index.html"]).contains(pdf));
    let brand = repository().join("mag/assets/brand");
    assert_eq!(
        a["favicon.svg"],
        std::fs::read(brand.join("mark.svg")).unwrap()
    );
    let wordmark = std::fs::read_to_string(brand.join("wordmark.svg")).unwrap();
    let body = &wordmark[wordmark.find("</title>").unwrap() + 8..wordmark.rfind("</svg>").unwrap()];
    assert!(String::from_utf8_lossy(&a["index.html"]).contains(body));
    std::fs::remove_dir_all(&base).unwrap();
}

fn check_layout(files: &BTreeMap<String, Vec<u8>>, path: &str, required: &[&str]) {
    let html = std::str::from_utf8(&files[path]).unwrap();
    for fragment in required {
        assert!(html.contains(fragment), "{path} is missing {fragment}");
        if fragment.ends_with(".css") || fragment.ends_with(".js") {
            assert!(files.contains_key(*fragment), "{path} needs {fragment}");
        }
    }
}

fn check_layouts(files: &BTreeMap<String, Vec<u8>>) {
    for page in [
        "index.html",
        "archive/index.html",
        "front.css",
        "home.css",
        "home.js",
        "archive.css",
        "archive.js",
        "menu.js",
        "011/index.html",
        "404.html",
        "search/index.html",
        "search-index.json",
        "search.js",
        "share.js",
        "site.css",
        "favicon.svg",
        "favicon.ico",
        "guides/index.html",
        "model-pricing/index.html",
        "pricing.js",
        "_headers",
        "apple-touch-icon.png",
        "og.png",
        "feed.xml",
        "sitemap.xml",
        "robots.txt",
    ] {
        assert!(files.contains_key(page), "missing {page}");
    }
    for path in files.keys().filter(|path| path.ends_with(".html")) {
        check_layout(files, path, &["site.css", "front.css", "menu.js"]);
        if path.starts_with("cards/") && path != "cards/index.html" {
            check_layout(files, path, &["cards.css", "cards.js", "data-flippable"]);
        }
    }
    check_layout(
        files,
        "index.html",
        &["home.css", "home.js", "downloads.js"],
    );
    check_layout(files, "archive/index.html", &["archive.css", "archive.js"]);
    check_layout(files, "about/index.html", &["info.css", "section about"]);
    check_layout(files, "404.html", &["info.css", "section lost"]);
    check_layout(
        files,
        "search/index.html",
        &["info.css", "search.js", "class=\"hits\"><li>"],
    );
    check_layout(
        files,
        "cards/index.html",
        &[
            "cards.css",
            "cards.js",
            "id=\"labs\"",
            "class=\"tiles\"",
            "class=\"card-preview\"",
        ],
    );
    check_card_links(&files["cards/index.html"]);
}

fn check_card_links(bytes: &[u8]) {
    let page = scraper::Html::parse_document(std::str::from_utf8(bytes).unwrap());
    let links = scraper::Selector::parse(".tiles a.card-preview").unwrap();
    let image = scraper::Selector::parse("img").unwrap();
    let mut cards = page.select(&links).peekable();
    assert!(cards.peek().is_some());
    for card in cards {
        assert!(card.text().all(|text| text.trim().is_empty()));
        let lab = card.attr("data-lab").unwrap();
        let alt = card.select(&image).next().unwrap().attr("alt").unwrap();
        let (name, maker) = alt.rsplit_once(" · ").unwrap();
        assert!(!name.is_empty() && !lab.is_empty());
        assert_eq!(maker, lab);
    }
}

fn check_archive(files: &BTreeMap<String, Vec<u8>>, config: &str) {
    let settings: toml::Value = toml::from_str(config).unwrap();
    let issues = settings["site"]["editions"].as_array().unwrap();
    let home = String::from_utf8_lossy(&files["index.html"]);
    assert!(home.contains("--desktop-fill:#") && home.contains("--phone-fill:#"));
    assert!(home.contains("href=\"./archive/\""));
    let xml = String::from_utf8_lossy(&files["sitemap.xml"]);
    assert!(xml.contains("/archive/</loc>"));
    let archive = String::from_utf8_lossy(&files["archive/index.html"]);
    let (shelf, grid) = archive.split_once("id=\"issue-index\"").unwrap();
    assert_eq!(shelf.matches("class=\"binding\"").count(), issues.len());
    assert_eq!(grid.matches("class=\"archive-card\"").count(), issues.len());
    for id in issues.iter().map(|v| v.as_str().unwrap()) {
        check_layout(
            files,
            &format!("{id}/index.html"),
            &[
                "issue.css",
                "downloads.js",
                "id=\"contents\"",
                "class=\"rank\"",
            ],
        );
        let record =
            std::fs::read_to_string(repository().join(format!("editions/{id}/publish.yaml")))
                .unwrap();
        let record: serde_norway::Value = serde_norway::from_str(&record).unwrap();
        let pages = record["en"]["pdf"]["pages"].as_u64().unwrap();
        assert!(shelf.contains(&format!(r#"--pages:{pages}" data-url="../{id}/""#)));
        assert!(grid.contains(&format!(r#"href="../{id}/""#)));
        assert!(files.contains_key(&format!("covers/{id}-en.jpg")));
    }
}

fn check_search(files: &BTreeMap<String, Vec<u8>>) {
    let index: serde_json::Value = serde_json::from_slice(&files["search-index.json"]).unwrap();
    let rows = index.as_array().unwrap();
    assert!(rows.len() > 50, "the search index is short");
    for story in rows {
        let path = format!("{}index.html", story["u"].as_str().unwrap());
        check_layout(
            files,
            &path,
            &[
                "reader.css",
                "reader.js",
                "class=\"read-toolbar\"",
                "class=\"prose\"",
            ],
        );
    }
    let row = rows
        .iter()
        .find(|r| r["u"].as_str().unwrap().starts_with("011/"))
        .unwrap();
    assert!(row["u"].as_str().unwrap().ends_with('/'));
    assert!(!row["t"].as_str().unwrap().is_empty());
    assert!(
        row["x"].as_str().unwrap().split_whitespace().count() > 50,
        "a piece carries no searchable text"
    );
}

fn check_discovery(files: &BTreeMap<String, Vec<u8>>, config: &str) {
    let settings: toml::Value = toml::from_str(config).unwrap();
    let base = url::Url::parse(settings["site"]["base_url"].as_str().unwrap()).unwrap();
    if let Some(tag) = settings["site"].get("google_site_verification") {
        let home = std::str::from_utf8(&files["index.html"]).unwrap();
        assert!(home.contains(&format!(
            r#"name="google-site-verification" content="{}""#,
            tag.as_str().unwrap()
        )));
    }
    let sitemap =
        roxmltree::Document::parse(std::str::from_utf8(&files["sitemap.xml"]).unwrap()).unwrap();
    let mut urls = BTreeSet::new();
    for node in sitemap.descendants().filter(|n| n.has_tag_name("loc")) {
        let loc = node.text().unwrap();
        if node.parent().unwrap().has_tag_name("url") {
            assert!(urls.insert(loc), "duplicate {loc}");
        } else {
            let path = loc.strip_prefix(base.as_str()).unwrap();
            assert!(files.contains_key(path), "missing image {path}");
        }
    }
    let selector = |s| scraper::Selector::parse(s).unwrap();
    let title = selector("h1");
    let links = selector(".outline a, .guide a, .guide-list a, .guide-index a, .related a, .pricing a, .model-facts a");
    let mut anchors = BTreeSet::new();
    let mut targets = BTreeSet::new();
    for path in files.keys().filter(|s| s.ends_with(".html")) {
        let url = base.join(path.trim_end_matches("index.html")).unwrap();
        let page = scraper::Html::parse_document(std::str::from_utf8(&files[path]).unwrap());
        assert_eq!(page.select(&title).count(), 1, "{url}");
        let robots = page
            .select(&selector("meta[name=robots]"))
            .next()
            .unwrap()
            .attr("content")
            .unwrap();
        if path == "search/index.html" || path.ends_with("/search/index.html") || path == "404.html"
        {
            assert!(
                robots.contains("noindex") && !urls.contains(url.as_str()),
                "{url}"
            );
            continue;
        }
        assert!(urls.remove(url.as_str()), "missing sitemap entry {url}");
        assert!(!robots.contains("noindex"), "{url}");
        check_metadata(&page, &url);
        anchors.insert(url.to_string());
        for element in page.select(&selector("[id]")) {
            let target = format!("{url}#{}", element.attr("id").unwrap());
            assert!(anchors.insert(target.clone()), "duplicate {target}");
        }
        for element in page.select(&links) {
            let href = element.attr("href").unwrap();
            targets.insert(url.join(href).unwrap().to_string());
        }
    }
    assert!(urls.is_empty(), "unpublished URLs {urls:?}");
    assert!(!targets.is_empty());
    let missing: Vec<_> = targets.difference(&anchors).collect();
    assert!(missing.is_empty(), "broken reading links {missing:?}");
}

fn check_metadata(page: &scraper::Html, url: &url::Url) {
    let selector = |s| scraper::Selector::parse(s).unwrap();
    let structured = selector("script[type='application/ld+json']");
    let canonical = selector("link[rel=canonical]");
    let mut tags = page.select(&canonical);
    assert_eq!(tags.next().unwrap().attr("href"), Some(url.as_str()));
    assert!(tags.next().is_none());
    let data: String = page.select(&structured).next().unwrap().text().collect();
    let ld: serde_json::Value = serde_json::from_str(&data).unwrap();
    let entity = &ld["@graph"][0];
    assert_eq!(entity["url"], url.as_str());
    assert_eq!(
        entity["description"],
        page.select(&selector("meta[name=description]"))
            .next()
            .unwrap()
            .attr("content")
            .unwrap()
    );
    if page.select(&selector("article.reading")).next().is_some() {
        check_article(page, entity);
    }
    if entity["@type"] != "WebSite" {
        let crumbs = ld["@graph"][1]["itemListElement"].as_array().unwrap();
        assert_eq!(crumbs.last().unwrap()["item"], url.as_str());
    }
}

fn check_article(page: &scraper::Html, entity: &serde_json::Value) {
    let select = |s| {
        page.select(&scraper::Selector::parse(s).unwrap())
            .next()
            .unwrap()
    };
    assert_eq!(entity["@type"], "Article");
    assert_eq!(entity["headline"], select("h1").text().collect::<String>());
    assert_eq!(
        entity["datePublished"],
        select(".article-head time").attr("datetime").unwrap()
    );
    if let Some(link) = page
        .select(&scraper::Selector::parse(".source a").unwrap())
        .next()
    {
        assert_eq!(entity["isBasedOn"], link.attr("href").unwrap());
    }
}
