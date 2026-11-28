use std::fs;
use std::path::Path;

const DETECTION: [&str; 6] = [
    "mag/src/book.rs",
    "mag/src/capture.rs",
    "mag/src/modelcard.rs",
    "mag/src/produce.rs",
    "mag/src/pdf_text.rs",
    "mag/src/model/doc.rs",
];

fn scanned_file(path: &Path) -> bool {
    if path
        .components()
        .any(|c| c.as_os_str() == "__pycache__" || c.as_os_str() == ".DS_Store")
    {
        return false;
    }
    if path.file_name().is_some_and(|n| n == "imagegen") {
        return true;
    }
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e, "rs" | "py" | "md" | "sh" | "json"))
}

fn offenders(root: &Path, dir: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            offenders(root, &path, found);
        } else if scanned_file(&path) {
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let relative = path.strip_prefix(root).unwrap().to_str().unwrap();
            for (n, line) in text.lines().enumerate() {
                let escaped = line.contains("\\u{2014}") && !DETECTION.contains(&relative);
                if line.contains('\u{2014}') || escaped {
                    found.push(format!("{relative}:{}", n + 1));
                }
            }
        }
    }
}

#[test]
fn no_em_dash_in_code_prompts_and_tools() {
    let mut found = Vec::new();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for target in ["mag/src", "prompts", "tools"] {
        offenders(root, &root.join(target), &mut found);
    }
    assert!(found.is_empty(), "U+2014 in: {}", found.join(", "));
}
