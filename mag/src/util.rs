use anyhow::{anyhow, bail, Context, Result};
use sha2::{Digest, Sha256};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread;

pub(crate) fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditionId(String);

pub fn edition_names(root: &Path) -> Result<Vec<String>> {
    let editions = root.join("editions");
    let mut names = Vec::new();
    if editions.is_dir() {
        for entry in
            fs::read_dir(&editions).with_context(|| format!("reading {}", editions.display()))?
        {
            let entry = entry?;
            if entry.path().is_dir() {
                names.push(entry.file_name().to_string_lossy().to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

impl EditionId {
    pub fn pick(given: &str, names: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut names: Vec<String> = names.into_iter().collect();
        names.sort();
        names.dedup();
        if names.iter().any(|n| n == given) {
            return Ok(Self(given.to_string()));
        }
        let mut hits: Vec<String> = names.into_iter().filter(|n| n.starts_with(given)).collect();
        match hits.len() {
            0 => bail!("no edition '{given}': no id or unambiguous prefix of one"),
            1 => Ok(Self(hits.remove(0))),
            _ => bail!("ambiguous edition '{given}': matches {}", hits.join(", ")),
        }
    }

    pub fn resolve(root: &Path, given: &str) -> Result<Self> {
        Self::pick(given, edition_names(root)?)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

pub(crate) fn prompts_path(file: &str) -> PathBuf {
    PathBuf::from("prompts").join(file)
}

pub fn resolve_assets_dir(configured: Option<&OsStr>, cwd: &Path) -> PathBuf {
    let candidates = [
        configured.map(PathBuf::from),
        Some(cwd.join("mag/assets")),
        Some(cwd.join("assets")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if let Ok(real) = candidate.canonicalize() {
            if real.is_dir() {
                return real;
            }
        }
    }
    let fallback = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    fallback.canonicalize().unwrap_or(fallback)
}

pub fn assets_dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let env_dir = std::env::var_os("MAG_ASSETS_DIR");
        let cwd = std::env::current_dir().unwrap_or_default();
        resolve_assets_dir(env_dir.as_deref(), &cwd)
    })
}

pub(crate) fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub(crate) fn sha256_hex(bytes: impl AsRef<[u8]>) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub(crate) fn link_or_copy(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> std::io::Result<()> {
    let (src, dst) = (src.as_ref(), dst.as_ref());
    if dst.exists() {
        let _ = fs::remove_file(dst);
    }
    fs::hard_link(src, dst).or_else(|_| fs::copy(src, dst).map(|_| ()))
}

pub(crate) fn safe_slug(slug: &str, label: &str) -> Result<()> {
    let clean = !slug.is_empty()
        && slug != "."
        && slug != ".."
        && !slug.contains(['/', '\\', '\0'])
        && crate::typeset::contained(Path::new(slug));
    if !clean {
        bail!("invalid {label} {slug:?}: must be a single path segment without '/' or '..'");
    }
    Ok(())
}

pub(crate) fn contains_word_phrase(haystack: &str, needle: &str) -> bool {
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return false;
    }
    let hay = haystack.to_lowercase();
    let mut from = 0;
    while let Some(rel) = hay[from..].find(&needle) {
        let start = from + rel;
        let end = start + needle.len();
        let left_ok = hay[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let right_ok = hay[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if left_ok && right_ok {
            return true;
        }
        from = start + hay[start..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

pub(crate) fn parallel<T: Sync, R: Send>(
    items: &[T],
    job: impl Fn(&T) -> Result<R> + Sync,
) -> Vec<Result<R>> {
    let job = &job;
    thread::scope(|scope| {
        let handles: Vec<_> = items
            .iter()
            .map(|item| scope.spawn(move || job(item)))
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err(anyhow!("worker thread panicked")))
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root_with(names: &[&str]) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "mag-edid-{}-{}",
            std::process::id(),
            names.join("-")
        ));
        for n in names {
            fs::create_dir_all(root.join("editions").join(n)).unwrap();
        }
        root
    }

    #[test]
    fn exact_id_wins_over_longer_ids() {
        let root = root_with(&["012", "0120"]);
        assert_eq!(EditionId::resolve(&root, "012").unwrap().as_str(), "012");
    }

    #[test]
    fn ambiguous_prefix_is_refused_with_candidates() {
        let root = root_with(&["010", "011", "012"]);
        let err = EditionId::resolve(&root, "01").unwrap_err().to_string();
        assert!(
            err.contains("ambiguous") && err.contains("010, 011, 012"),
            "{err}"
        );
        assert_eq!(EditionId::resolve(&root, "011").unwrap().as_str(), "011");
    }

    #[test]
    fn unique_prefix_resolves_and_unknown_id_is_refused() {
        let root = root_with(&["010", "011"]);
        assert_eq!(EditionId::resolve(&root, "010").unwrap().as_str(), "010");
        let err = EditionId::resolve(&root, "099").unwrap_err().to_string();
        assert!(err.contains("no edition '099'"), "{err}");
    }

    #[test]
    fn assets_dir_prefers_env_then_repo_root_then_crate_dir() {
        let scratch = std::env::temp_dir().join(format!("mag-assets-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        let custom = scratch.join("nix-store-assets");
        let repo = scratch.join("repo");
        fs::create_dir_all(&custom).unwrap();
        fs::create_dir_all(repo.join("mag/assets")).unwrap();
        assert_eq!(
            resolve_assets_dir(Some(custom.as_os_str()), &repo),
            custom.canonicalize().unwrap()
        );
        assert_eq!(
            resolve_assets_dir(None, &repo),
            repo.join("mag/assets").canonicalize().unwrap()
        );
        assert_eq!(
            resolve_assets_dir(None, &repo.join("mag")),
            repo.join("mag/assets").canonicalize().unwrap()
        );
        let _ = fs::remove_dir_all(&scratch);
    }
}
