use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("mag-publish-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("prompts")).unwrap();
    std::fs::create_dir_all(root.join("tmp")).unwrap();
    std::fs::create_dir_all(root.join("editions/011")).unwrap();
    std::fs::write(root.join("editions/011/edition.yaml"), "title: Trust\n").unwrap();
    std::fs::write(
        root.join("magazine.toml"),
        "[publication]\nname = \"Berreta Futura\"\n\n[site]\nbase_url = \"https://b.example\"\neditions = [\"011\"]\nrepo = \"o/r\"\n",
    )
    .unwrap();
    std::fs::write(root.join("a.pdf"), "%PDF-1.7 english").unwrap();
    epub(&root, "011", "en", "Trust");
    std::fs::write(root.join("booklet-a4-cover.pdf"), "%PDF-1.7 cover").unwrap();
    std::fs::write(root.join("booklet-a4-interior.pdf"), "%PDF-1.7 inside").unwrap();
    render_record(&root, "011", "en");
    root
}

fn epub(root: &Path, id: &str, lang: &str, title: &str) {
    use std::io::Write;
    let mut file = zip::ZipWriter::new(std::fs::File::create(root.join("a.epub")).unwrap());
    file.start_file(
        "OEBPS/content.opf",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    write!(file, r#"<package unique-identifier="uid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">https://b.example/{id}/{lang}</dc:identifier><dc:language>{lang}</dc:language><dc:title>{title}</dc:title></metadata></package>"#).unwrap();
    file.finish().unwrap();
}

#[test]
fn supplied_epub_must_match_the_reader() {
    let root = scratch("epub");
    let path = fake_gh(&root);
    for (id, lang) in [("012", "en"), ("011", "es")] {
        epub(&root, id, lang, "Trust");
        let result = publish(&root, &path, &["--epub", "a.epub", "--dry-run"]);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("EPUB"));
    }
    assert!(log(&root).is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

fn render_record(root: &Path, id: &str, language: &str) {
    use sha2::{Digest, Sha256};
    let manifest = serde_json::json!({"edition": {"id":id, "title":"Trust"}, "publication":{"language":language}});
    std::fs::write(root.join("edition-manifest.json"), manifest.to_string()).unwrap();
    std::fs::write(
        root.join("preflight.json"),
        r#"{"reader":{"page_count":72}}"#,
    )
    .unwrap();
    let sums = [
        "a.pdf",
        "booklet-a4-cover.pdf",
        "booklet-a4-interior.pdf",
        "edition-manifest.json",
        "preflight.json",
    ]
    .map(|name| {
        let bytes = std::fs::read(root.join(name)).unwrap();
        let file = if name == "a.pdf" { "reader.pdf" } else { name };
        format!("{}  {file}\n", hex::encode(Sha256::digest(bytes)))
    })
    .concat();
    std::fs::write(root.join("SHA256SUMS"), sums).unwrap();
}

#[test]
fn rejects_mixed_render_files_before_contacting_github() {
    let root = scratch("mixed");
    let path = fake_gh(&root);
    let refused = |why: &str| {
        for flags in [&["--epub", "a.epub"][..], &["--dry-run"]] {
            let out = publish(&root, &path, flags);
            assert!(!out.status.success(), "{out:?}");
            assert!(
                String::from_utf8_lossy(&out.stderr).contains(why),
                "{out:?}"
            );
            assert!(log(&root).is_empty());
        }
    };
    render_record(&root, "012", "en");
    refused("012");
    render_record(&root, "011", "es");
    refused("es");
    render_record(&root, "011", "en");
    for name in [
        "a.pdf",
        "booklet-a4-cover.pdf",
        "booklet-a4-interior.pdf",
        "edition-manifest.json",
        "preflight.json",
    ] {
        let file = root.join(name);
        let original = std::fs::read(&file).unwrap();
        std::fs::write(&file, "%PDF-mismatch").unwrap();
        refused("checksum");
        std::fs::write(file, original).unwrap();
    }
    std::fs::remove_dir_all(root).unwrap();
}

fn fake_gh(root: &Path) -> String {
    let bin = root.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let stub = bin.join("gh");
    std::fs::write(
        &stub,
        "#!/bin/sh\necho \"$@\" >> gh.log\nif [ \"$1\" = api ]; then cat release.json || exit 1; fi\nif [ \"$1 $2\" = \"release create\" ]; then echo '{\"assets\":[]}' > release.json; fi\n",
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let convert = bin.join("ebook-convert");
    std::fs::write(
        &convert,
        "#!/bin/sh\nprintf '%60s' '' > \"$2\"\nprintf BOOKMOBI >> \"$2\"\ncat \"$1\" >> \"$2\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&convert, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("{}:{}", bin.display(), std::env::var("PATH").unwrap())
}

fn publish(root: &Path, path: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mag"))
        .args(["publish", "011", "--pdf", "a.pdf"])
        .args(args)
        .env("PATH", path)
        .env("TMPDIR", root.join("tmp"))
        .current_dir(root)
        .output()
        .unwrap()
}

fn log(root: &Path) -> Vec<String> {
    std::fs::read_to_string(root.join("gh.log"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn a_dry_run_calls_no_gh_and_writes_nothing_and_a_wrong_file_is_refused() {
    let root = scratch("dry");
    let path = fake_gh(&root);
    std::fs::write(root.join("fake.pdf"), "<html>").unwrap();
    let out = publish(&root, &path, &["--epub", "a.epub", "--dry-run"]);
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(
        stdout.contains("as berreta-futura-011-en.pdf to o/r"),
        "{stdout}"
    );
    assert!(
        stdout.contains("as berreta-futura-011-en.epub to o/r"),
        "{stdout}"
    );
    assert!(
        stdout.contains("as berreta-futura-011-en.mobi to o/r"),
        "{stdout}"
    );
    assert!(
        stdout.contains("as berreta-futura-011-en-a4-booklet.zip to o/r"),
        "{stdout}"
    );
    assert!(log(&root).is_empty());
    assert!(!root.join("editions/011/publish.yaml").exists());
    let refused = Command::new(env!("CARGO_BIN_EXE_mag"))
        .args(["publish", "011", "--pdf", "fake.pdf"])
        .env("PATH", &path)
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&refused.stderr).contains("is not a pdf"));
    assert!(log(&root).is_empty());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn publish_creates_the_release_once_uploads_with_clobber_and_skips_what_is_unchanged() {
    let root = scratch("live");
    let path = fake_gh(&root);
    let out = publish(&root, &path, &["--epub", "a.epub"]);
    assert!(out.status.success(), "{out:?}");
    let calls = log(&root);
    let stdout = String::from_utf8(out.stdout).unwrap();
    let commit = stdout.find("git commit").unwrap();
    assert!(commit < stdout.find("mag site").unwrap(), "{stdout}");
    assert!(stdout.contains("mag site --check"), "{stdout}");
    assert_eq!(calls.len(), 6, "{calls:?}");
    assert_eq!(calls[0], "api repos/o/r/releases/tags/issue-011");
    assert_eq!(
        calls[1],
        "release create issue-011 --repo o/r --title Issue 011: Trust --notes  --latest=false"
    );
    for (call, name) in [(&calls[2], "pdf"), (&calls[3], "epub"), (&calls[4], "mobi")] {
        assert!(call.starts_with("release upload issue-011 "), "{call}");
        assert!(call.contains(&format!(
            "berreta-futura-011-en.{name} --clobber --repo o/r"
        )));
    }
    assert!(calls[5].contains("berreta-futura-011-en-a4-booklet.zip --clobber --repo o/r"));
    let yaml = root.join("editions/011/publish.yaml");
    let record = std::fs::read_to_string(&yaml).unwrap();
    let data: serde_norway::Value = serde_norway::from_str(&record).unwrap();
    assert_eq!(data["en"]["pdf"]["pages"].as_u64(), Some(72));
    assert!(data["en"]["epub"]["pages"].is_null());
    assert!(record.contains("booklet:"), "{record}");
    let base = "https://github.com/o/r/releases/download/issue-011/berreta-futura-011-en";
    assert!(record.contains(&format!("url: {base}.pdf")), "{record}");
    assert!(record.contains(&format!("url: {base}.epub")), "{record}");
    assert!(record.contains(&format!("url: {base}.mobi")), "{record}");
    assert!(record.contains("bytes: 16") && record.contains("sha256: a85679e8"));
    let digest = record
        .lines()
        .find_map(|l| l.trim().strip_prefix("sha256: a85679e8"))
        .unwrap();
    let pdf = format!("a85679e8{digest}");
    std::fs::write(
        root.join("release.json"),
        format!("{{\"assets\":[{{\"name\":\"berreta-futura-011-en.pdf\",\"digest\":\"sha256:{pdf}\"}}]}}"),
    )
    .unwrap();
    std::fs::remove_file(root.join("gh.log")).unwrap();
    epub(&root, "011", "en", "Changed");
    let out = publish(&root, &path, &["--epub", "a.epub"]);
    assert!(out.status.success(), "{out:?}");
    let calls = log(&root);
    assert_eq!(calls.len(), 4, "{calls:?}");
    assert!(calls[1].contains("berreta-futura-011-en.epub --clobber"));
    assert!(calls[2].contains("berreta-futura-011-en.mobi --clobber"));
    let record = std::fs::read_to_string(&yaml).unwrap();
    assert!(
        record.contains(&format!(
            "bytes: {}",
            root.join("a.epub").metadata().unwrap().len()
        )),
        "{record}"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_failed_epub_upload_leaves_publish_yaml_unchanged_and_no_staging_dir() {
    let root = scratch("fail");
    let path = fake_gh(&root);
    let stub = root.join("bin/gh");
    let body = std::fs::read_to_string(&stub).unwrap();
    std::fs::write(
        &stub,
        body.replace(
            "if [ \"$1\" = api ]",
            "case \"$*\" in *.epub*) echo boom >&2; exit 1;; esac\nif [ \"$1\" = api ]",
        ),
    )
    .unwrap();
    let out = publish(&root, &path, &["--epub", "a.epub"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("publish.yaml is unchanged"));
    assert!(!root.join("editions/011/publish.yaml").exists());
    assert_eq!(std::fs::read_dir(root.join("tmp")).unwrap().count(), 0);
    std::fs::remove_dir_all(&root).unwrap();
}
