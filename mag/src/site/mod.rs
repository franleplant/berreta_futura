use crate::model::kinds::RenderOperation;
mod about;
mod cards;
pub mod epub;
mod feed;
mod html;
mod images;
mod logo;

use crate::model::manifest::{load_translation, Edition};
use crate::model::shared::parse_yaml;
use crate::model::spec::EditionFile;
use crate::render::{request, resolve_edition_dir_in, RenderArgs};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct SiteArgs {
    #[arg(
        long,
        default_value = "site",
        help = "Directory to write the static site into (replaced on every run)"
    )]
    pub out: PathBuf,
    #[arg(
        long,
        help = "Rebuild into a temp dir and fail if it differs from --out"
    )]
    pub check: bool,
}

#[derive(Deserialize)]
struct Config {
    site: SiteConfig,
}

#[derive(Deserialize)]
pub struct SiteConfig {
    pub base_url: String,
    pub google_site_verification: Option<String>,
    pub editions: Vec<String>,
    pub repo: String,
    pub home: Option<Home>,
}

#[derive(Deserialize)]
pub struct Home {
    edition: String,
    language: String,
    intro: String,
    stories: Vec<String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Asset {
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<std::num::NonZeroU32>,
}

impl Asset {
    fn download_url(&self) -> String {
        format!("{}?v={}", self.url, &self.sha256[..8])
    }
}

#[derive(Deserialize, Serialize, Default, Debug)]
#[serde(deny_unknown_fields)]
pub struct Assets {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf: Option<Asset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epub: Option<Asset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobi: Option<Asset>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub booklet: Option<Asset>,
}

pub type PublishRecord = BTreeMap<String, Assets>;

pub struct Issue {
    pub editions: Vec<Edition>,
    pub assets: PublishRecord,
}

const FONTS: [&str; 17] = [
    "web/EBGaramond-Italic.woff2",
    "web/EBGaramond-SemiBold.woff2",
    "web/ArchivoCondensed-Bold.woff2",
    "archivo/OFL.txt",
    "web/EBGaramond-Regular.woff2",
    "ebgaramond/OFL.txt",
    "web/Geist-Variable.woff2",
    "web/Geist-Italic-Variable.woff2",
    "web/GeistMono-Regular.woff2",
    "web/NotoSansMath-Regular.woff2",
    "web/NotoEmoji-Variable.woff2",
    "web/Inter-Regular.woff2",
    "geist/OFL.txt",
    "geist-mono/OFL.txt",
    "noto-sans-math/OFL.txt",
    "noto-emoji/OFL.txt",
    "inter/LICENSE.txt",
];

fn check_font_coverage(files: &[(String, String)]) -> Result<()> {
    let text = fs::read_to_string(crate::util::assets_dir().join("fonts/web/coverage.txt"))
        .context("reading web/coverage.txt; run tools/webfonts.py")?;
    let bound = |s: &str| u32::from_str_radix(s, 16).unwrap_or(u32::MAX);
    let stacks: Vec<(&str, Vec<(u32, u32)>)> = text
        .lines()
        .filter_map(|line| line.split_once(": "))
        .map(|(name, runs)| {
            let runs = runs.split(' ').filter_map(|r| r.split_once('-'));
            (name, runs.map(|(lo, hi)| (bound(lo), bound(hi))).collect())
        })
        .collect();
    ensure!(
        !stacks.is_empty(),
        "web/coverage.txt lists no stacks; run tools/webfonts.py"
    );
    for (path, body) in files.iter().filter(|(p, _)| p.ends_with(".html")) {
        for (name, runs) in &stacks {
            let lacks = |c: &char| {
                !c.is_control()
                    && !runs
                        .iter()
                        .any(|&(lo, hi)| (lo..=hi).contains(&(*c as u32)))
            };
            if let Some(c) = body.chars().find(lacks) {
                bail!("{path}: {c:?} (U+{:04X}) is missing from the {name} web font stack; subset it in tools/webfonts.py", c as u32);
            }
        }
    }
    Ok(())
}

pub fn config(root: &Path) -> Result<SiteConfig> {
    let text = fs::read_to_string(root.join("magazine.toml")).context("reading magazine.toml")?;
    let config: Config =
        toml::from_str(&text).context("magazine.toml needs a full [site] table")?;
    Ok(config.site)
}

pub fn parse_publish_record(text: &str, path: &str) -> Result<PublishRecord> {
    let record: PublishRecord = serde_norway::from_str(text).with_context(|| {
        let old = text.lines().any(|line| line.starts_with("pdfs:"));
        match old {
            true => format!("{path} is the old Drive format; re-run `mag publish NNN --pdf <file> [--epub <file>]` and commit it"),
            false => format!("reading {path}"),
        }
    })?;
    for asset in record
        .values()
        .flat_map(|a| [&a.pdf, &a.epub, &a.mobi, &a.booklet])
        .flatten()
    {
        ensure!(
            asset.sha256.len() == 64
                && asset
                    .sha256
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
            "{path}: sha256 must be 64 lowercase hex characters, got {}",
            asset.sha256
        );
    }
    Ok(record)
}

pub fn publish_record(path: &Path) -> Result<PublishRecord> {
    match path.is_file() {
        true => parse_publish_record(&fs::read_to_string(path)?, &path.display().to_string()),
        false => Ok(PublishRecord::new()),
    }
}

struct Scratch;

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(scratch_root()).ok();
    }
}

fn tree_files(dir: &Path, root: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        match path.is_dir() {
            true => tree_files(&path, root, out)?,
            false => {
                out.insert(
                    path.strip_prefix(root)?.display().to_string(),
                    fs::read(&path)?,
                );
            }
        }
    }
    Ok(())
}

fn check(args: &SiteArgs) -> Result<i32> {
    let fresh = std::env::temp_dir().join(format!("mag-site-check-{}", std::process::id()));
    let built = build(&args.out_with(&fresh));
    let (mut old, mut new) = (BTreeMap::new(), BTreeMap::new());
    let compared = built.and_then(|_| {
        ensure!(args.out.is_dir(), "{} does not exist", args.out.display());
        tree_files(&args.out, &args.out, &mut old)?;
        tree_files(&fresh, &fresh, &mut new)
    });
    fs::remove_dir_all(&fresh).ok();
    compared?;
    let paths: BTreeSet<_> = old.keys().chain(new.keys()).collect();
    let differing: Vec<_> = paths
        .into_iter()
        .filter(|p| old.get(*p) != new.get(*p))
        .collect();
    for path in &differing {
        println!("differs: {path}");
    }
    ensure!(
        differing.is_empty(),
        "{} is out of date in {} paths; run mag site and commit it",
        args.out.display(),
        differing.len()
    );
    println!("site: {} matches a fresh build", args.out.display());
    Ok(0)
}

pub fn run(args: &SiteArgs) -> Result<i32> {
    match args.check {
        true => check(args),
        false => build(args).map(|()| {
            println!(
                "\nnext: mag site --out {0} --check, then commit {0}, push, and run uv run tools/deploy.py",
                args.out.display()
            );
            0
        }),
    }
}

impl SiteArgs {
    fn out_with(&self, out: &Path) -> SiteArgs {
        SiteArgs {
            out: out.to_path_buf(),
            check: false,
        }
    }
}

pub struct AtHead {
    _lock: fs::File,
}

fn git(dir: &Path, args: &[&str]) -> Result<String> {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .context("running git")?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

pub fn at_head(live: &Path) -> Result<(PathBuf, AtHead)> {
    let snapshot = live.join(".magazine/site-head");
    fs::create_dir_all(live.join(".magazine"))?;
    let lock = fs::File::create(live.join(".magazine/site-head.lock"))?;
    lock.lock()?;
    let head = git(live, &["rev-parse", "HEAD"])?;
    if !snapshot.join(".git").exists() {
        git(live, &["worktree", "prune"])?;
        let path = snapshot.to_string_lossy();
        git(
            live,
            &["worktree", "add", "--no-checkout", "--detach", &path, &head],
        )?;
    }
    git(
        &snapshot,
        &[
            "sparse-checkout",
            "set",
            "--no-cone",
            "/*",
            "!/site/",
            "!/editions/*/art/rounds/",
            "!/editions/*/prototypes/",
        ],
    )?;
    git(
        &snapshot,
        &["checkout", "--quiet", "--force", "--detach", &head],
    )?;
    let guard = AtHead { _lock: lock };
    Ok((snapshot, guard))
}

fn build(args: &SiteArgs) -> Result<()> {
    let _scratch = Scratch;
    let root = std::env::current_dir()?.canonicalize()?;
    let cache = root.join(".magazine/site-cache");
    let (site, about, mut issues, deck, links, jackets) = {
        let (head, _at) = at_head(&root)?;
        let site = config(&head)?;
        let about = about::load(&head)?;
        let issues = crate::util::parallel(&site.editions, |id| issue(&head, id))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        let host = site
            .base_url
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_end_matches('/');
        let deck = cards::load(&head, &cache, host, &issues)?;
        let jackets = crate::util::parallel(&issues, |issue| {
            issue
                .editions
                .iter()
                .map(|edition| jacket(&head, &cache, edition))
                .collect::<Result<Vec<_>>>()
        })
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
        (site, about, issues, deck, short_links(&head)?, jackets)
    };
    issues.sort_by(|a, b| b.editions[0].id.cmp(&a.editions[0].id));
    prepare(&args.out)?;
    fs::create_dir_all(args.out.join("covers"))?;
    for (name, source) in jackets.into_iter().flatten() {
        fs::copy(source, args.out.join(name))?;
    }
    let mut paths = html::image_paths(&issues);
    paths.extend(cards::image_paths(&deck));
    paths.sort();
    paths.dedup();
    let images = images::encode_all(&paths, &args.out, &cache)?;
    let name = issues
        .first()
        .map_or("Magazine", |i| i.editions[0].publication_name.as_str())
        .to_string();
    let logo = logo::build(&name)?;
    let files = html::pages(
        &issues,
        &deck,
        &images,
        (&site, &about),
        &name,
        &logo.inline,
    )?;
    check_font_coverage(&files)?;
    for (path, body) in &files {
        let target = args.out.join(path);
        fs::create_dir_all(target.parent().context("a page has no parent")?)?;
        fs::write(&target, body)?;
    }
    fs::write(args.out.join("favicon.svg"), &logo.favicon)?;
    fs::write(args.out.join("favicon.ico"), &logo.ico)?;
    fs::write(args.out.join("apple-touch-icon.png"), &logo.touch)?;
    fs::write(args.out.join("og.png"), &logo.card)?;
    fs::write(args.out.join("_redirects"), links)?;
    fs::write(
        args.out.join("_headers"),
        include_str!("../../assets/site-headers.txt"),
    )?;
    let fonts = args.out.join("fonts");
    fs::create_dir_all(&fonts)?;
    for font in FONTS {
        let name = font.replace("web/", "").replace('/', "-");
        fs::copy(
            crate::util::assets_dir().join("fonts").join(font),
            fonts.join(name),
        )?;
    }
    println!(
        "site: {} pages, {} images, {} bytes in {}",
        files.len(),
        images.len(),
        tree_bytes(&args.out)?,
        args.out.display()
    );
    Ok(())
}

pub fn short_links(root: &Path) -> Result<String> {
    let mut links: BTreeMap<String, String> = BTreeMap::new();
    let mut indexes: Vec<PathBuf> = fs::read_dir(root.join("editions"))?
        .flatten()
        .map(|entry| entry.path().join("source-codes/codes.json"))
        .filter(|path| path.is_file())
        .collect();
    indexes.sort();
    for index in indexes {
        let doc: serde_json::Value = serde_json::from_str(&fs::read_to_string(&index)?)
            .with_context(|| format!("parsing {}", index.display()))?;
        for row in doc["codes"].as_array().into_iter().flatten() {
            let (Some(payload), Some(target)) = (row["payload"].as_str(), row["target"].as_str())
            else {
                continue;
            };
            let code = payload.rsplit_once("/s/").map_or(payload, |(_, code)| code);
            ensure!(
                !target.contains(char::is_whitespace),
                "{}: short link target {target:?} holds whitespace",
                index.display()
            );
            let previous = links.insert(format!("/s/{code}"), target.to_string());
            ensure!(
                previous.as_deref().is_none_or(|p| p == target),
                "short link /s/{code} points at both {} and {target}",
                previous.unwrap_or_default()
            );
        }
    }
    Ok(links
        .iter()
        .map(|(from, to)| format!("{from} {to} 302\n"))
        .collect())
}

fn tree_bytes(dir: &Path) -> Result<u64> {
    let mut total = 0;
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        total += match path.is_dir() {
            true => tree_bytes(&path)?,
            false => fs::metadata(&path)?.len(),
        };
    }
    Ok(total)
}

fn jacket_name(edition: &Edition) -> String {
    format!("covers/{}-{}.jpg", edition.id, edition.language)
}

fn jacket(root: &Path, cache: &Path, edition: &Edition) -> Result<(String, PathBuf)> {
    use crate::typeset::cover;
    const WIDTH: f64 = 740.0;
    let key = cover::preview_key(root, edition)?;
    let art = edition
        .cover_art
        .as_ref()
        .map(fs::read)
        .transpose()?
        .unwrap_or_default();
    let digest = crate::util::sha256_hex([key.as_bytes(), &WIDTH.to_le_bytes(), &art].concat());
    let path = cache.join(format!("jacket-{digest}.jpg"));
    if !path.is_file() {
        let work = scratch_root().join(&edition.id).join(&edition.language);
        let jpeg = cover::preview(root, edition, &work, WIDTH)
            .with_context(|| format!("typesetting the web cover of issue {}", edition.id))?;
        fs::create_dir_all(cache)?;
        crate::caller::write_atomic(&path, jpeg)?;
    }
    Ok((jacket_name(edition), path))
}

fn prepare(out: &Path) -> Result<()> {
    if out.exists() {
        let ours = out.join("site.css").is_file() || fs::read_dir(out)?.next().is_none();
        if !ours {
            bail!(
                "{} exists and is not a site this command wrote; pick another --out",
                out.display()
            );
        }
        fs::remove_dir_all(out)?;
    }
    fs::create_dir_all(out)?;
    for (file, source) in [
        ("pricing.js", include_str!("../../assets/pricing.js")),
        ("issue.css", include_str!("../../assets/issue.css")),
        ("reader.css", include_str!("../../assets/reader.css")),
        ("reader.js", include_str!("../../assets/reader.js")),
        ("cards.css", include_str!("../../assets/cards.css")),
        ("info.css", include_str!("../../assets/info.css")),
        ("downloads.js", include_str!("../../assets/downloads.js")),
        ("front.css", include_str!("../../assets/front.css")),
        ("home.css", include_str!("../../assets/home.css")),
        ("archive.css", include_str!("../../assets/archive.css")),
        ("menu.js", include_str!("../../assets/menu.js")),
        ("home.js", include_str!("../../assets/home.js")),
        ("archive.js", include_str!("../../assets/archive.js")),
    ] {
        fs::write(out.join(file), source)?;
    }
    fs::write(out.join("share.js"), include_str!("../../assets/share.js"))?;
    fs::write(out.join("cards.js"), include_str!("../../assets/cards.js"))?;
    fs::write(
        out.join("search.js"),
        include_str!("../../assets/search.js"),
    )?;
    Ok(fs::write(
        out.join("site.css"),
        include_str!("../../assets/site.css"),
    )?)
}

fn committed_text(root: &Path, path: &str) -> Result<String> {
    let output = std::process::Command::new("git")
        .args(["show", &format!("HEAD:{path}")])
        .current_dir(root)
        .output()
        .context("running git show")?;
    anyhow::ensure!(
        output.status.success(),
        "{path} is not committed at HEAD; mag site publishes committed files only"
    );
    Ok(String::from_utf8(output.stdout)?)
}

fn tracked_files(root: &Path, dir: &str) -> Result<BTreeSet<String>> {
    let output = std::process::Command::new("git")
        .args(["ls-files", "-z", "--", dir])
        .current_dir(root)
        .output()
        .context("running git ls-files")?;
    anyhow::ensure!(output.status.success(), "git ls-files failed for {dir}");
    Ok(String::from_utf8(output.stdout)?
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect())
}

pub fn newest_tracked_run(
    tracked: &BTreeSet<String>,
    dir: &str,
    articles: &[String],
    editorial: bool,
) -> Option<String> {
    let prefix = format!("{dir}/");
    let runs: BTreeSet<&str> = tracked
        .iter()
        .filter_map(|path| path.strip_prefix(&prefix)?.split_once('/'))
        .map(|(run, _)| run)
        .filter(|run| run.starts_with("run-"))
        .collect();
    let has = |run: &str, file: String| tracked.contains(&format!("{prefix}{run}/{file}"));
    runs.into_iter()
        .rev()
        .find(|run| {
            (!editorial || has(run, "editorial/final.md".into()))
                && articles
                    .iter()
                    .all(|id| has(run, format!("articles/{id}/final.md")))
        })
        .map(str::to_string)
}

fn scratch_root() -> PathBuf {
    std::env::temp_dir().join(format!("mag-site-{}", std::process::id()))
}

pub fn issue(root: &Path, id: &str) -> Result<Issue> {
    let dir = resolve_edition_dir_in(root, id)?;
    let rel = dir.to_string_lossy().replace('\\', "/");
    let yaml: EditionFile = parse_yaml(&committed_text(root, &format!("{rel}/edition.yaml"))?)?;
    let articles: Vec<String> = yaml
        .articles
        .into_iter()
        .map(|article| article.id)
        .filter(|id| !id.is_empty())
        .collect();
    let tracked = tracked_files(root, &rel)?;
    let run = newest_tracked_run(&tracked, &rel, &articles, yaml.editorial.is_some())
        .with_context(|| format!("{rel} has no git-tracked complete run"))?;
    let scratch = scratch_root().join(id);
    if scratch.exists() {
        fs::remove_dir_all(&scratch)?;
    }
    let args = RenderArgs {
        edition: Some(id.to_string()),
        operation: RenderOperation::RenderEdition,
        article: None,
        langs: None,
        run: Some(format!("{rel}/{run}")),
        no_legibility: true,
        prune: false,
    };
    let request = request(&args, root)?;
    let staged = scratch.join("staged");
    for row in &request.inputs {
        let target = staged.join(&row.target_path);
        fs::create_dir_all(target.parent().context("a staged file has no parent")?)?;
        crate::util::link_or_copy(&row.source_path, &target)?;
    }
    let base =
        crate::typeset::layout::edition(&staged, &request.edition_id, &request.publication_name)?;
    let editions = request
        .languages
        .iter()
        .map(|language| {
            let edition = match *language == request.primary_language {
                true => base.clone(),
                false => load_translation(&staged, &base, language)?,
            };
            crate::typeset::tone::print_figures(edition, &staged)
        })
        .collect::<Result<Vec<_>>>()?;
    let publish_path = format!("{rel}/publish.yaml");
    let assets = match tracked.contains(&publish_path) {
        true => parse_publish_record(&committed_text(root, &publish_path)?, &publish_path)?,
        false => PublishRecord::new(),
    };
    Ok(Issue { editions, assets })
}

#[cfg(test)]
mod tests {
    use super::{newest_tracked_run, short_links};
    use std::collections::BTreeSet;
    use std::fs;

    fn set(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(std::string::ToString::to_string).collect()
    }

    #[test]
    fn the_newest_complete_tracked_run_wins_and_incomplete_ones_are_skipped() {
        let ids = vec!["a".to_string(), "b".to_string()];
        let tracked = set(&[
            "editions/011/run-1/articles/a/final.md",
            "editions/011/run-1/articles/b/final.md",
            "editions/011/run-2/articles/a/final.md",
            "editions/011/run-2/articles/b/final.md",
            "editions/011/run-3/articles/a/final.md",
            "editions/011/run-3/articles/b/draft.md",
            "editions/0110/run-9/articles/a/final.md",
        ]);
        assert_eq!(
            newest_tracked_run(&tracked, "editions/011", &ids, false),
            Some("run-2".to_string())
        );
        assert_eq!(
            newest_tracked_run(&tracked, "editions/011", &ids, true),
            None
        );
        assert_eq!(
            newest_tracked_run(&set(&[]), "editions/011", &ids, false),
            None
        );
    }

    #[test]
    fn short_links_redirect_each_code_once_and_refuse_a_clash() {
        let root = std::env::temp_dir().join(format!("mag-short-links-{}", std::process::id()));
        let write = |edition: &str, rows: &str| {
            let dir = root.join("editions").join(edition).join("source-codes");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("codes.json"), format!("{{\"codes\": [{rows}]}}")).unwrap();
        };
        let code = crate::sourcecodes::short_code("some-source");
        assert_eq!(code.len(), 6);
        assert_eq!(code, crate::sourcecodes::short_code("some-source"));
        write("001", r#"{"payload": "example.com/direct"}"#);
        write(
            "002",
            &format!(
                r#"{{"payload": "b.example/s/{code}", "target": "https://example.com/a/very/long/article"}}"#
            ),
        );
        assert_eq!(
            short_links(&root).unwrap(),
            format!("/s/{code} https://example.com/a/very/long/article 302\n")
        );
        write(
            "003",
            &format!(
                r#"{{"payload": "b.example/s/{code}", "target": "https://example.com/other"}}"#
            ),
        );
        assert!(short_links(&root).is_err());
        fs::remove_dir_all(&root).ok();
    }
}
