use crate::caller::write_atomic;
use crate::model::records::slug;
use crate::render::{publication_name, resolve_edition_dir};
use crate::site::{config, publish_record, Asset};
use anyhow::{ensure, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(clap::Args)]
pub struct PublishArgs {
    #[arg(help = "Edition id, e.g. 011")]
    pub edition: String,
    #[arg(
        long,
        help = "The approved PDF, uploaded to the issue's GitHub Release"
    )]
    pub pdf: PathBuf,
    #[arg(
        long,
        help = "The EPUB to upload with it; without it, publish builds one with `mag epub` (every issue ships both, plus a Kindle MOBI converted from it)"
    )]
    pub epub: Option<PathBuf>,
    #[arg(long, default_value = "en", help = "The language these files are")]
    pub lang: String,
    #[arg(
        long = "dry-run",
        help = "Print what would be uploaded instead of running gh (nothing is written)"
    )]
    pub dry_run: bool,
}

struct Staging(PathBuf);

impl Drop for Staging {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

struct Render<'a> {
    dir: &'a Path,
    sums: String,
    edition: serde_json::Value,
}

impl<'a> Render<'a> {
    fn check(sums: &str, name: &str, digest: &str) -> Result<()> {
        let mut found = sums
            .lines()
            .filter_map(|line| line.split_once("  "))
            .filter(|(_, file)| *file == name);
        ensure!(found.next() == Some((digest, name)) && found.next().is_none(),
            "render checksum missing or mismatched for {name}, pass the approved reader.pdf of a full render");
        Ok(())
    }

    fn reader_pages(&self) -> Result<Option<std::num::NonZeroU32>> {
        let name = "preflight.json";
        if !self
            .sums
            .lines()
            .any(|line| line.ends_with("  preflight.json"))
        {
            return Ok(None);
        }
        let bytes = fs::read(self.dir.join(name))?;
        Self::check(&self.sums, name, &crate::util::sha256_hex(&bytes))?;
        let report: serde_json::Value = serde_json::from_slice(&bytes)?;
        Ok(Some(
            serde_json::from_value(report["reader"]["page_count"].clone())
                .context("reading reader page count from preflight.json")?,
        ))
    }

    fn verify(pdf: &'a Path, digest: &str, id: &str, language: &str) -> Result<Self> {
        let dir = pdf.parent().context("--pdf has no parent directory")?;
        let sums = crate::util::read(&dir.join("SHA256SUMS"))?;
        Self::check(&sums, "reader.pdf", digest)?;
        let name = "edition-manifest.json";
        let bytes =
            fs::read(dir.join(name)).context("reading edition-manifest.json beside --pdf")?;
        Self::check(&sums, name, &crate::util::sha256_hex(&bytes))?;
        let manifest: serde_json::Value = serde_json::from_slice(&bytes)?;
        let edition = manifest
            .get("edition")
            .context("render manifest has no edition")?
            .clone();
        ensure!(
            edition["id"] == id && manifest["publication"]["language"] == language,
            "render is for {} / {}, expected {id} / {language}",
            edition["id"],
            manifest["publication"]["language"]
        );
        Ok(Self { dir, sums, edition })
    }
}

#[derive(Clone, Copy)]
enum Format {
    Pdf,
    Epub,
    Mobi,
    Booklet,
}

struct Upload {
    kind: Format,
    source: PathBuf,
    name: String,
    asset: Asset,
}

pub fn run(args: &PublishArgs) -> Result<i32> {
    let root = std::env::current_dir()?;
    let site = config(&root)?;
    let dir = resolve_edition_dir(&args.edition)?;
    let edition = dir
        .file_name()
        .context("no edition dir name")?
        .to_string_lossy();
    ensure!(
        args.lang.len() == 2 && args.lang.bytes().all(|b| b.is_ascii_lowercase()),
        "--lang takes a two-letter code like en or es, not {}",
        args.lang
    );
    let tag = format!("issue-{edition}");
    let stem = format!(
        "{}-{edition}-{}",
        slug(&publication_name(&root)?),
        args.lang
    );
    let url = |name: &str| {
        format!(
            "https://github.com/{}/releases/download/{tag}/{name}",
            site.repo
        )
    };
    let staging = std::env::temp_dir().join(format!("mag-publish-{}", std::process::id()));
    fs::create_dir_all(staging.join("booklet"))?;
    let _staging = Staging(staging.clone());
    let mut pdf = upload(&args.pdf, Format::Pdf, format!("{stem}.pdf"), &url)?;
    let render = Render::verify(&args.pdf, &pdf.asset.sha256, &edition, &args.lang)?;
    pdf.asset.pages = render.reader_pages()?;
    let zip = booklet_zip(&render, &staging.join("booklet"), &stem)?;
    let booklet = upload(
        &zip,
        Format::Booklet,
        format!("{stem}-a4-booklet.zip"),
        &url,
    )?;
    let path = dir.join("publish.yaml");
    if let Some(epub) = &args.epub {
        crate::site::epub::validate(epub, &edition, &args.lang)
            .with_context(|| format!("checking EPUB {}", epub.display()))?;
    }
    if args.dry_run {
        let epub_source = args
            .epub
            .clone()
            .unwrap_or_else(|| dir.join("epub").join(format!("{stem}.epub")));
        let mobi_source = staging.join("kindle").join(format!("{stem}.mobi"));
        for (source, name) in [
            (&pdf.source, &pdf.name),
            (&epub_source, &format!("{stem}.epub")),
            (&mobi_source, &format!("{stem}.mobi")),
            (&booklet.source, &booklet.name),
        ] {
            println!(
                "dry run, not uploading: gh release upload {tag} {} as {} to {}",
                source.display(),
                name,
                site.repo
            );
        }
        println!("would write {}", path.display());
        return Ok(0);
    }
    let epub = match &args.epub {
        Some(epub) => epub.clone(),
        None => {
            crate::site::epub::build(
                &crate::site::epub::EpubArgs {
                    edition: args.edition.clone(),
                    lang: args.lang.clone(),
                    cover: Some(render.dir.join("cover.png")),
                },
                Some(&render.edition),
            )?;
            dir.join("epub").join(format!("{stem}.epub"))
        }
    };
    let mobi = kindle(&epub, &staging.join("kindle").join(format!("{stem}.mobi")))?;
    let uploads = vec![
        pdf,
        upload(&epub, Format::Epub, format!("{stem}.epub"), &url)?,
        upload(&mobi, Format::Mobi, format!("{stem}.mobi"), &url)?,
        booklet,
    ];
    let title = render.edition["title"]
        .as_str()
        .context("render manifest has no title")?;
    release(
        &site.repo,
        &tag,
        &format!("Issue {edition}: {title}"),
        &path,
        &staging,
        &args.lang,
        uploads,
    )?;
    next_steps(&path, &edition, &args.lang);
    Ok(0)
}

fn next_steps(path: &Path, edition: &str, lang: &str) {
    println!("wrote {}", path.display());
    println!(
        "\nnext: commit the download record before building the site from HEAD:\n  \
         git add {0} && git commit -m 'edition {edition}: publish the {1} downloads' -- {0}\n  \
         include {edition} in [site] editions and commit magazine.toml if needed\n  \
         mag site && mag site --check\n  \
         git add site && git commit -m 'site: update edition {edition}' -- site && git push\n  \
         uv run tools/deploy.py",
        path.display(),
        lang
    );
}

fn release(
    repo: &str,
    tag: &str,
    title: &str,
    path: &Path,
    staging: &Path,
    language: &str,
    uploads: Vec<Upload>,
) -> Result<()> {
    let current = current_digests(repo, tag, title)?;
    let _lock = crate::caller::RepoLock::acquire()?;
    let mut record = publish_record(path)?;
    for one in uploads {
        match current.contains(&format!("{}:{}", one.name, one.asset.sha256)) {
            true => println!("unchanged on the release, skipped: {}", one.name),
            false => send(repo, tag, staging, &one)?,
        }
        let assets = record.entry(language.to_string()).or_default();
        match one.kind {
            Format::Pdf => assets.pdf = Some(one.asset),
            Format::Booklet => assets.booklet = Some(one.asset),
            Format::Mobi => assets.mobi = Some(one.asset),
            Format::Epub => assets.epub = Some(one.asset),
        }
    }
    write_atomic(path, serde_norway::to_string(&record)?)?;
    Ok(())
}

fn booklet_zip(render: &Render<'_>, into: &Path, stem: &str) -> Result<PathBuf> {
    let zip_path = into.join(format!("{stem}-a4-booklet.zip"));
    let mut zip = zip::ZipWriter::new(fs::File::create(&zip_path)?);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
        .last_modified_time(zip::DateTime::default());
    for part in ["cover", "interior"] {
        let name = format!("booklet-a4-{part}.pdf");
        let source = render.dir.join(&name);
        let bytes = fs::read(&source).with_context(|| {
            format!(
                "publish ships the A4 booklet from beside --pdf; {} is missing (pass the reader.pdf of a full render)",
                source.display()
            )
        })?;
        Render::check(&render.sums, &name, &crate::util::sha256_hex(&bytes))?;
        zip.start_file(format!("{stem}-a4-{part}.pdf"), options)?;
        std::io::Write::write_all(&mut zip, &bytes)?;
    }
    zip.finish()?;
    Ok(zip_path)
}

fn kindle(epub: &Path, mobi: &Path) -> Result<PathBuf> {
    let tool = std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|dir| dir.join("ebook-convert"))
                .find(|tool| tool.exists())
        })
        .unwrap_or_else(|| "/Applications/calibre.app/Contents/MacOS/ebook-convert".into());
    fs::create_dir_all(mobi.parent().context("no kindle dir")?)?;
    let out = Command::new(&tool)
        .arg(epub)
        .arg(mobi)
        .args(["--mobi-file-type", "both"])
        .output()
        .context("running ebook-convert for the Kindle MOBI; install Calibre: brew install --cask calibre")?;
    ensure!(
        out.status.success(),
        "ebook-convert could not make the Kindle MOBI: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bytes = fs::read(mobi)?;
    ensure!(
        bytes.get(60..68) == Some(b"BOOKMOBI".as_slice()),
        "{} is not a MOBI",
        mobi.display()
    );
    Ok(mobi.to_path_buf())
}

fn upload(path: &Path, kind: Format, name: String, url: &dyn Fn(&str) -> String) -> Result<Upload> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    if matches!(kind, Format::Pdf) {
        ensure!(
            bytes.starts_with(b"%PDF-"),
            "{} is not a pdf",
            path.display()
        );
    }
    Ok(Upload {
        kind,
        source: path.to_path_buf(),
        asset: Asset {
            url: url(&name),
            bytes: bytes.len() as u64,
            sha256: crate::util::sha256_hex(&bytes),
            pages: None,
        },
        name,
    })
}

fn gh(args: &[&str]) -> Result<std::process::Output> {
    Command::new("gh")
        .args(args)
        .output()
        .context("running gh; is the GitHub CLI installed and logged in?")
}

fn current_digests(repo: &str, tag: &str, title: &str) -> Result<Vec<String>> {
    let found = gh(&["api", &format!("repos/{repo}/releases/tags/{tag}")])?;
    if !found.status.success() {
        let made = gh(&[
            "release",
            "create",
            tag,
            "--repo",
            repo,
            "--title",
            title,
            "--notes",
            "",
            "--latest=false",
        ])?;
        ensure!(
            made.status.success(),
            "gh could not create release {tag}: {}",
            String::from_utf8_lossy(&made.stderr)
        );
        return Ok(Vec::new());
    }
    let release: serde_json::Value = serde_json::from_slice(&found.stdout)?;
    Ok(release["assets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let digest = a["digest"].as_str()?.strip_prefix("sha256:")?;
            Some(format!("{}:{digest}", a["name"].as_str()?))
        })
        .collect())
}

fn send(repo: &str, tag: &str, staging: &Path, one: &Upload) -> Result<()> {
    let staged = staging.join(&one.name);
    fs::copy(&one.source, &staged)?;
    ensure!(
        crate::package::release::sha256(&staged)? == one.asset.sha256,
        "{} changed during publish",
        one.name
    );
    let out = gh(&[
        "release",
        "upload",
        tag,
        &staged.to_string_lossy(),
        "--clobber",
        "--repo",
        repo,
    ])?;
    ensure!(
        out.status.success(),
        "the upload of {} failed; publish.yaml is unchanged: {}",
        one.name,
        String::from_utf8_lossy(&out.stderr)
    );
    println!("uploaded {}", one.name);
    Ok(())
}
