use crate::typeset::content::Tree;
use crate::typeset::decisions::{render_tree, Mark};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};

pub const ROOT: &str = "/root.typ";
pub const TEMPLATE: &str = "/template.typ";
const PRELUDE: &str = "#import \"/template.typ\": *\n";
const WORDMARK: &str = include_str!("../../assets/brand/wordmark.svg");
const MARK: &str = include_str!("../../assets/brand/mark.svg");
const MARK_SQUARE: &str = include_str!("../../assets/brand/mark-square.svg");

type MediaKey = (PathBuf, Option<std::time::SystemTime>, u64);

struct Shared {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    media: Mutex<HashMap<MediaKey, Bytes>>,
}

static SHARED: OnceLock<Shared> = OnceLock::new();

pub struct Sources {
    shared: &'static Shared,
    main: FileId,
    roots: Vec<PathBuf>,
    texts: HashMap<FileId, Source>,
    marks: HashMap<FileId, Vec<Mark>>,
}

pub fn id(path: &str) -> Result<FileId> {
    let vpath = VirtualPath::new(path).map_err(|e| anyhow::anyhow!("{path}: {e}"))?;
    Ok(RootedPath::new(VirtualRoot::Project, vpath).intern())
}

fn ttfs(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            out.extend(ttfs(&path)?);
        } else if path.extension().is_some_and(|e| e == "ttf" || e == "otf") {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

fn faces(dir: &Path) -> Result<Vec<Font>> {
    let mut fonts = Vec::new();
    for file in ttfs(dir)? {
        let bytes =
            Bytes::new(std::fs::read(&file).with_context(|| format!("{}", file.display()))?);
        fonts.extend(Font::iter(bytes));
    }
    anyhow::ensure!(!fonts.is_empty(), "no fonts found under {}", dir.display());
    Ok(fonts)
}

fn canonical(root: &Path) -> Result<PathBuf> {
    root.canonicalize()
        .with_context(|| format!("render root {}", root.display()))
}

#[cfg(test)]
pub fn fixture_roots() -> Vec<PathBuf> {
    vec![
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"),
        std::env::temp_dir(),
    ]
}

pub fn font_dir() -> &'static Path {
    static FONTS: OnceLock<PathBuf> = OnceLock::new();
    FONTS.get_or_init(|| crate::util::assets_dir().join("fonts"))
}

fn shared() -> Result<&'static Shared> {
    if let Some(loaded) = SHARED.get() {
        return Ok(loaded);
    }
    let fonts = faces(font_dir())?;
    Ok(SHARED.get_or_init(|| Shared {
        library: LazyHash::new(Library::default()),
        book: LazyHash::new(FontBook::from_fonts(&fonts)),
        fonts,
        media: Mutex::default(),
    }))
}

impl Sources {
    pub fn new(tree: &Tree, template: &str, root: &str) -> Result<Self> {
        let mut texts = HashMap::new();
        let mut marks = HashMap::new();
        for (path, rendered) in render_tree(tree, PRELUDE)? {
            let file = id(&format!("/{path}"))?;
            texts.insert(file, Source::new(file, rendered.text));
            marks.insert(file, rendered.marks);
        }
        for (path, text) in [(TEMPLATE, template), (ROOT, root)] {
            let file = id(path)?;
            texts.insert(file, Source::new(file, text.to_string()));
        }
        Ok(Self {
            shared: shared()?,
            roots: vec![canonical(crate::util::assets_dir())?],
            main: id(ROOT)?,
            texts,
            marks,
        })
    }

    #[cfg(test)]
    pub fn fixture(tree: &Tree, template: &str, root: &str) -> Result<Self> {
        Self::new(tree, template, root)?.allowing(&fixture_roots())
    }

    pub fn allowing(mut self, roots: &[PathBuf]) -> Result<Self> {
        for root in roots {
            self.roots.push(canonical(root)?);
        }
        Ok(self)
    }

    pub fn update(&mut self, tree: &Tree) -> Result<()> {
        let template_id = id(TEMPLATE)?;
        let mut marks = HashMap::new();
        for (path, rendered) in render_tree(tree, PRELUDE)? {
            let file = id(&format!("/{path}"))?;
            match self.texts.get_mut(&file) {
                Some(source) if source.text() == rendered.text => {}
                Some(source) => {
                    source.replace(&rendered.text);
                }
                None => {
                    self.texts.insert(file, Source::new(file, rendered.text));
                }
            }
            marks.insert(file, rendered.marks);
        }
        self.texts.retain(|file, _| {
            *file == self.main || *file == template_id || marks.contains_key(file)
        });
        self.marks = marks;
        Ok(())
    }

    fn read(&self, path: &str) -> FileResult<Bytes> {
        let io = |error| FileError::from_io(error, Path::new(path));
        let real = Path::new(path).canonicalize().map_err(io)?;
        if !self.roots.iter().any(|root| real.starts_with(root)) {
            return Err(FileError::Other(Some(
                format!("{path} is outside the render directory and the asset roots").into(),
            )));
        }
        let meta = std::fs::metadata(&real).map_err(io)?;
        let key = (real.clone(), meta.modified().ok(), meta.len());
        if let Some(hit) = self
            .shared
            .media
            .lock()
            .expect("the media cache is not poisoned")
            .get(&key)
            .cloned()
        {
            return Ok(hit);
        }
        let bytes = Bytes::new(std::fs::read(&real).map_err(io)?);
        self.shared
            .media
            .lock()
            .expect("the media cache is not poisoned")
            .insert(key, bytes.clone());
        Ok(bytes)
    }

    pub fn marks(&self, file: FileId) -> &[Mark] {
        self.marks.get(&file).map_or(&[], Vec::as_slice)
    }

    pub fn files(&self) -> Vec<FileId> {
        self.marks.keys().copied().collect()
    }
}

impl World for Sources {
    fn library(&self) -> &LazyHash<Library> {
        &self.shared.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.shared.book
    }

    fn main(&self) -> FileId {
        self.main
    }

    fn source(&self, file: FileId) -> FileResult<Source> {
        self.texts
            .get(&file)
            .cloned()
            .ok_or_else(|| FileError::NotFound(PathBuf::from(format!("{:?}", file.vpath()))))
    }

    fn file(&self, file: FileId) -> FileResult<Bytes> {
        let path = file.vpath().get_with_slash();
        match path {
            "/brand/wordmark.svg" => return Ok(Bytes::from_string(WORDMARK)),
            "/brand/mark.svg" => return Ok(Bytes::from_string(MARK)),
            "/brand/mark-square.svg" => return Ok(Bytes::from_string(MARK_SQUARE)),
            _ => {}
        }
        if let Ok(source) = self.source(file) {
            return Ok(Bytes::from_string(source.text().to_string()));
        }
        self.read(path)
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.shared.fonts.get(index).cloned()
    }

    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_outside_the_allowed_roots_is_refused_and_one_inside_loads() {
        let dir = std::env::temp_dir().join(format!("mag-world-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("plate.bin");
        std::fs::write(&path, b"plate").unwrap();
        let file = id(path.canonicalize().unwrap().to_str().unwrap()).unwrap();
        let bare = Sources::new(&Tree::default(), "", "").unwrap();
        assert!(bare.file(file).is_err());
        let allowed = Sources::new(&Tree::default(), "", "")
            .unwrap()
            .allowing(std::slice::from_ref(&dir))
            .unwrap();
        assert_eq!(allowed.file(file).unwrap().as_slice(), b"plate");
        assert!(bare.file(file).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
