use super::shared::load_yaml;
use anyhow::{bail, Context, Result};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde_norway::{Mapping, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum Inline {
    Text(String),
    Emphasis(Vec<Inline>),
    Strong(Vec<Inline>),
    Code(String),
    Link {
        destination: String,
        title: Option<String>,
        children: Vec<Inline>,
    },
    LineBreak {
        hard: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        children: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    FencedCode {
        code: String,
        info: String,
    },
    Quote(Vec<Block>),
    List {
        ordered: bool,
        start: u64,
        items: Vec<Vec<Block>>,
    },
    HorizontalRule,
    Table(Vec<Vec<Vec<Inline>>>),
}

#[derive(Debug, Clone)]
pub struct Document {
    pub metadata: Mapping,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Copy, PartialEq)]
enum Until {
    Heading,
    Paragraph,
    BlockQuote,
    List,
    Item,
    CodeBlock,
    TableCell,
    Emphasis,
    Strong,
    Link,
}

pub fn inline_text(inlines: &[Inline]) -> String {
    inlines
        .iter()
        .map(|inline| match inline {
            Inline::Text(value) | Inline::Code(value) => value.clone(),
            Inline::Emphasis(children)
            | Inline::Strong(children)
            | Inline::Link { children, .. } => inline_text(children),
            Inline::LineBreak { .. } => "\n".to_string(),
        })
        .collect()
}

fn markdown_events(markdown: &str) -> Parser<'_> {
    Parser::new_ext(markdown, Options::ENABLE_TABLES)
}

pub(crate) struct CodeSpan {
    pub range: std::ops::Range<usize>,
    pub block: Option<String>,
}

pub(crate) fn code_spans(markdown: &str) -> Vec<CodeSpan> {
    let mut spans = Vec::new();
    let mut events = markdown_events(markdown).into_offset_iter();
    while let Some((event, range)) = events.next() {
        match event {
            Event::Code(_) => spans.push(CodeSpan { range, block: None }),
            Event::Start(Tag::CodeBlock(_)) => {
                let mut code = String::new();
                for (part, _) in events.by_ref() {
                    match part {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(text) => code.push_str(&text),
                        _ => {}
                    }
                }
                if code.ends_with('\n') {
                    code.pop();
                }
                spans.push(CodeSpan {
                    range,
                    block: Some(code),
                });
            }
            _ => {}
        }
    }
    spans
}

pub fn parse_publication_document(markdown: &str) -> Result<Document> {
    parse_with_body(markdown).map(|(doc, _)| doc)
}

pub(crate) fn parse_with_body(markdown: &str) -> Result<(Document, String)> {
    let (metadata, body) = split_frontmatter(markdown)?;
    let events: Vec<Event> = markdown_events(&body).collect();
    let mut index = 0;
    let blocks = parse_blocks(&events, &mut index, None)?;
    if index != events.len() {
        bail!("Markdown parser left unconsumed block tokens");
    }
    Ok((Document { metadata, blocks }, body))
}

const SUPERSCRIPTS: [(char, char); 16] = [
    ('0', '\u{2070}'),
    ('1', '\u{b9}'),
    ('2', '\u{b2}'),
    ('3', '\u{b3}'),
    ('4', '\u{2074}'),
    ('5', '\u{2075}'),
    ('6', '\u{2076}'),
    ('7', '\u{2077}'),
    ('8', '\u{2078}'),
    ('9', '\u{2079}'),
    ('+', '\u{207a}'),
    ('-', '\u{207b}'),
    ('\u{2212}', '\u{207b}'),
    ('=', '\u{207c}'),
    ('(', '\u{207d}'),
    (')', '\u{207e}'),
];
const SUBSCRIPTS: [(char, char); 16] = [
    ('0', '\u{2080}'),
    ('1', '\u{2081}'),
    ('2', '\u{2082}'),
    ('3', '\u{2083}'),
    ('4', '\u{2084}'),
    ('5', '\u{2085}'),
    ('6', '\u{2086}'),
    ('7', '\u{2087}'),
    ('8', '\u{2088}'),
    ('9', '\u{2089}'),
    ('+', '\u{208a}'),
    ('-', '\u{208b}'),
    ('\u{2212}', '\u{208b}'),
    ('=', '\u{208c}'),
    ('(', '\u{208d}'),
    (')', '\u{208e}'),
];

type Script = (&'static str, &'static [(char, char)], char);

fn script_close(tag: &str) -> Option<Script> {
    match tag.trim().to_ascii_lowercase().as_str() {
        "<sup>" => Some(("</sup>", &SUPERSCRIPTS, '^')),
        "<sub>" => Some(("</sub>", &SUBSCRIPTS, '_')),
        _ => None,
    }
}

fn script(events: &[Event], index: &mut usize, tag: &str) -> String {
    let (close, table, mark) = script_close(tag).expect("checked by the caller");
    let mut inner = String::new();
    while let Some(event) = events.get(*index) {
        *index += 1;
        match event {
            Event::InlineHtml(end) if end.trim().eq_ignore_ascii_case(close) => break,
            Event::Text(text) | Event::Code(text) | Event::InlineHtml(text) => inner.push_str(text),
            _ => {}
        }
    }
    let lookup = |c: char| table.iter().find(|(from, _)| *from == c).map(|(_, to)| *to);
    inner
        .trim()
        .chars()
        .map(lookup)
        .collect::<Option<String>>()
        .unwrap_or_else(|| format!("{mark}({})", inner.trim()))
}

fn fallback_glyphs(body: &str) -> String {
    body.chars()
        .filter(|c| *c != '\u{ad}')
        .map(|c| match c {
            '\u{2011}' | '\u{2212}' => '-',
            other => other,
        })
        .collect()
}

pub fn split_frontmatter(markdown: &str) -> Result<(Mapping, String)> {
    let lines = split_lines_keepends(markdown);
    if lines.is_empty() || trim_eol(lines[0]) != "---" {
        return Ok((Mapping::new(), markdown.to_string()));
    }
    for (index, line) in lines.iter().enumerate().skip(1) {
        let marker = trim_eol(line);
        if marker != "---" && marker != "..." {
            continue;
        }
        let header: String = lines[1..index].concat();
        return Ok((
            frontmatter_mapping(load_header(&header)?)?,
            lines[index + 1..].concat(),
        ));
    }
    Ok((Mapping::new(), markdown.to_string()))
}

fn load_header(header: &str) -> Result<Value> {
    load_yaml(header).map_err(|exc| anyhow::anyhow!("Invalid YAML frontmatter: {exc}"))
}

fn frontmatter_mapping(parsed: Value) -> Result<Mapping> {
    match parsed {
        Value::Null => Ok(Mapping::new()),
        Value::Mapping(mapping) => {
            for key in mapping.keys() {
                if !key.is_string() {
                    bail!("YAML frontmatter must be a mapping with string keys");
                }
            }
            for value in mapping.values() {
                check_frozen(value)?;
            }
            Ok(mapping)
        }
        _ => bail!("YAML frontmatter must be a mapping with string keys"),
    }
}

fn check_frozen(value: &Value) -> Result<()> {
    match value {
        Value::Mapping(mapping) => {
            for key in mapping.keys() {
                if !key.is_string() {
                    bail!("YAML frontmatter mappings must use string keys");
                }
            }
            mapping.values().try_for_each(check_frozen)
        }
        Value::Sequence(items) => items.iter().try_for_each(check_frozen),
        _ => Ok(()),
    }
}

fn split_lines_keepends(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((position, character)) = chars.next() {
        if !is_line_boundary(character) {
            continue;
        }
        let mut end = position + character.len_utf8();
        if character == '\r' && chars.peek().map(|(_, next)| *next) == Some('\n') {
            chars.next();
            end += 1;
        }
        lines.push(&text[start..end]);
        start = end;
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

fn is_line_boundary(character: char) -> bool {
    matches!(
        character,
        '\n' | '\r'
            | '\u{b}'
            | '\u{c}'
            | '\u{1c}'
            | '\u{1d}'
            | '\u{1e}'
            | '\u{85}'
            | '\u{2028}'
            | '\u{2029}'
    )
}

fn trim_eol(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}

fn parse_blocks(events: &[Event], index: &mut usize, until: Option<Until>) -> Result<Vec<Block>> {
    let mut blocks = Vec::new();
    while *index < events.len() {
        if let (Event::End(end), Some(boundary)) = (&events[*index], until) {
            if closes(*end, boundary) {
                *index += 1;
                return Ok(blocks);
            }
        }
        if is_inline_start(&events[*index]) {
            blocks.push(Block::Paragraph(parse_loose_inlines(events, index)?));
            continue;
        }
        blocks.push(parse_block(events, index)?);
    }
    match until {
        Some(_) => bail!("Unclosed Markdown block"),
        None => Ok(blocks),
    }
}

fn is_inline_start(event: &Event) -> bool {
    matches!(
        event,
        Event::Text(_)
            | Event::Code(_)
            | Event::InlineHtml(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Start(Tag::Emphasis | Tag::Strong | Tag::Link { .. })
    )
}

fn parse_loose_inlines(events: &[Event], index: &mut usize) -> Result<Vec<Inline>> {
    let mut inlines = Vec::new();
    while *index < events.len() && is_inline_start(&events[*index]) {
        inlines.push(parse_inline(events, index)?);
    }
    Ok(inlines)
}

fn parse_block(events: &[Event], index: &mut usize) -> Result<Block> {
    let event = &events[*index];
    *index += 1;
    match event {
        Event::Start(Tag::Heading { level, .. }) => Ok(Block::Heading {
            level: heading_level(*level),
            children: parse_inlines(events, index, Until::Heading)?,
        }),
        Event::Start(Tag::Paragraph) => Ok(Block::Paragraph(parse_inlines(
            events,
            index,
            Until::Paragraph,
        )?)),
        Event::Start(Tag::BlockQuote(_)) => Ok(Block::Quote(parse_blocks(
            events,
            index,
            Some(Until::BlockQuote),
        )?)),
        Event::Start(Tag::List(start)) => parse_list(events, index, *start),
        Event::Start(Tag::CodeBlock(kind)) => parse_code_block(events, index, kind),
        Event::Rule => Ok(Block::HorizontalRule),
        Event::Start(Tag::Table(_)) => parse_table(events, index),
        other => bail!("Unsupported Markdown block token: {other:?}"),
    }
}

fn parse_list(events: &[Event], index: &mut usize, start: Option<u64>) -> Result<Block> {
    let mut items = Vec::new();
    while *index < events.len() {
        match &events[*index] {
            Event::End(end) if closes(*end, Until::List) => {
                *index += 1;
                return Ok(Block::List {
                    ordered: start.is_some(),
                    start: start.unwrap_or(1),
                    items,
                });
            }
            Event::Start(Tag::Item) => {
                *index += 1;
                items.push(parse_blocks(events, index, Some(Until::Item))?);
            }
            other => bail!("Unsupported Markdown list token: {other:?}"),
        }
    }
    bail!("Unclosed Markdown list")
}

fn parse_table(events: &[Event], index: &mut usize) -> Result<Block> {
    let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();
    while *index < events.len() {
        *index += 1;
        match &events[*index - 1] {
            Event::End(TagEnd::Table) => return Ok(Block::Table(rows)),
            Event::Start(Tag::TableHead | Tag::TableRow) => rows.push(Vec::new()),
            Event::End(TagEnd::TableHead | TagEnd::TableRow) => {}
            Event::Start(Tag::TableCell) => {
                let cell = parse_inlines(events, index, Until::TableCell)?;
                rows.last_mut()
                    .context("Markdown table cell outside a row")?
                    .push(cell);
            }
            other => bail!("Unsupported Markdown table token: {other:?}"),
        }
    }
    bail!("Unclosed Markdown table")
}

fn parse_code_block(events: &[Event], index: &mut usize, kind: &CodeBlockKind) -> Result<Block> {
    let info = match kind {
        CodeBlockKind::Fenced(info) => info.to_string(),
        CodeBlockKind::Indented => String::new(),
    };
    let mut code = String::new();
    while *index < events.len() {
        match &events[*index] {
            Event::End(end) if closes(*end, Until::CodeBlock) => {
                *index += 1;
                return Ok(Block::FencedCode { code, info });
            }
            Event::Text(text) => {
                code.push_str(text);
                *index += 1;
            }
            other => bail!("Unsupported Markdown code token: {other:?}"),
        }
    }
    bail!("Unclosed Markdown code block")
}

fn parse_inlines(events: &[Event], index: &mut usize, until: Until) -> Result<Vec<Inline>> {
    let mut inlines = Vec::new();
    while *index < events.len() {
        if let Event::End(end) = &events[*index] {
            if closes(*end, until) {
                *index += 1;
                return Ok(inlines);
            }
        }
        inlines.push(parse_inline(events, index)?);
    }
    bail!("Unclosed Markdown inline span")
}

fn parse_inline(events: &[Event], index: &mut usize) -> Result<Inline> {
    let event = &events[*index];
    *index += 1;
    match event {
        Event::InlineHtml(tag) if script_close(tag).is_some() => {
            Ok(Inline::Text(script(events, index, tag)))
        }
        Event::Text(text) | Event::InlineHtml(text) => Ok(Inline::Text(fallback_glyphs(text))),
        Event::Code(text) => Ok(Inline::Code(text.to_string())),
        Event::SoftBreak => Ok(Inline::LineBreak { hard: false }),
        Event::HardBreak => Ok(Inline::LineBreak { hard: true }),
        Event::Start(Tag::Emphasis) => Ok(Inline::Emphasis(parse_inlines(
            events,
            index,
            Until::Emphasis,
        )?)),
        Event::Start(Tag::Strong) => {
            Ok(Inline::Strong(parse_inlines(events, index, Until::Strong)?))
        }
        Event::Start(Tag::Link {
            dest_url, title, ..
        }) => Ok(Inline::Link {
            destination: dest_url.to_string(),
            title: (!title.is_empty()).then(|| title.to_string()),
            children: parse_inlines(events, index, Until::Link)?,
        }),
        other => bail!("Unsupported Markdown inline token: {other:?}"),
    }
}

fn closes(end: TagEnd, until: Until) -> bool {
    matches!(
        (end, until),
        (TagEnd::Heading(_), Until::Heading)
            | (TagEnd::Paragraph, Until::Paragraph)
            | (TagEnd::BlockQuote(_), Until::BlockQuote)
            | (TagEnd::List(_), Until::List)
            | (TagEnd::Item, Until::Item)
            | (TagEnd::CodeBlock, Until::CodeBlock)
            | (TagEnd::TableCell, Until::TableCell)
            | (TagEnd::Emphasis, Until::Emphasis)
            | (TagEnd::Strong, Until::Strong)
            | (TagEnd::Link, Until::Link)
    )
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

pub fn block_signature(blocks: &[Block]) -> Vec<String> {
    blocks.iter().map(descriptor).collect()
}

fn descriptor(block: &Block) -> String {
    match block {
        Block::Heading { level, .. } => format!("h{level}"),
        Block::Paragraph(_) => "body".to_string(),
        Block::FencedCode { .. } => "code".to_string(),
        Block::HorizontalRule => "rule".to_string(),
        Block::Table(rows) => format!(
            "table[{}]",
            rows.iter()
                .map(|row| row.len().to_string())
                .collect::<Vec<_>>()
                .join(",")
        ),
        Block::Quote(children) => format!("quote[{}]", joined(children, ",")),
        Block::List {
            ordered,
            start,
            items,
        } => {
            let name = if *ordered { "ol" } else { "ul" };
            let start = if *ordered && *start != 1 {
                format!("@{start}")
            } else {
                String::new()
            };
            let items: Vec<String> = items.iter().map(|item| joined(item, ",")).collect();
            format!("{name}{start}[{}]", items.join(";"))
        }
    }
}

fn joined(blocks: &[Block], separator: &str) -> String {
    blocks
        .iter()
        .map(descriptor)
        .collect::<Vec<_>>()
        .join(separator)
}

const OPENING_CONTEXT: [char; 13] = [
    '(', '[', '{', '\u{2018}', '\u{201c}', '\u{ab}', '\u{a1}', '\u{bf}', '-', '\u{2010}',
    '\u{2013}', '\u{2014}', '/',
];

pub fn educate_reader_quotes(text: &str) -> String {
    if !text.contains('\'') && !text.contains('"') {
        return text.to_string();
    }
    let mut characters: Vec<char> = text.chars().collect();
    for index in 0..characters.len() {
        let character = characters[index];
        if character != '\'' && character != '"' {
            continue;
        }
        let previous = if index > 0 {
            Some(characters[index - 1])
        } else {
            None
        };
        let following = characters.get(index + 1).copied();
        let opens = previous.is_none_or(|c| c.is_whitespace() || OPENING_CONTEXT.contains(&c));
        characters[index] = educated(character, previous, following, opens);
    }
    characters.into_iter().collect()
}

fn educated(character: char, previous: Option<char>, following: Option<char>, opens: bool) -> char {
    if character == '"' {
        return if opens { '\u{201c}' } else { '\u{201d}' };
    }
    if previous.is_some_and(char::is_alphanumeric) {
        return '\u{2019}';
    }
    if opens && following.is_some_and(char::is_alphabetic) {
        return '\u{2018}';
    }
    '\u{2019}'
}

pub fn fold_reader_characters(text: &str) -> String {
    text.replace('\u{a0}', " ")
}

pub const CODE_TAB: usize = 2;

pub fn code_display(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut column = 0;
    for character in fold_reader_characters(code).chars() {
        match character {
            '\t' => {
                let pad = CODE_TAB - column % CODE_TAB;
                out.extend(std::iter::repeat_n(' ', pad));
                column += pad;
            }
            '\n' => {
                out.push('\n');
                column = 0;
            }
            other => {
                out.push(other);
                column += 1;
            }
        }
    }
    out
}

pub fn is_settable(character: char, settable: &BTreeSet<u32>) -> bool {
    character.is_ascii()
        || character.is_whitespace()
        || character.is_control()
        || settable.contains(&(character as u32))
}

pub fn settable_codepoints(fonts: &Path) -> Result<BTreeSet<u32>> {
    static BUNDLED: std::sync::OnceLock<BTreeSet<u32>> = std::sync::OnceLock::new();
    if fonts == crate::typeset::world::font_dir() {
        if let Some(cached) = BUNDLED.get() {
            return Ok(cached.clone());
        }
        let loaded = load_settable_codepoints(fonts)?;
        return Ok(BUNDLED.get_or_init(|| loaded).clone());
    }
    load_settable_codepoints(fonts)
}

fn load_settable_codepoints(fonts: &Path) -> Result<BTreeSet<u32>> {
    let mut faces = Vec::new();
    collect_faces(fonts, &mut faces)?;
    if faces.is_empty() {
        bail!(
            "The publication ships no reader faces under {}",
            fonts.display()
        );
    }
    let mut settable = BTreeSet::new();
    for face in &faces {
        settable.extend(face_codepoints(face)?);
    }
    Ok(settable)
}

fn collect_faces(directory: &Path, into: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_faces(&path, into)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "ttf" || extension == "otf")
        {
            into.push(path);
        }
    }
    Ok(())
}

const CMAP_PREFERENCES: [(u16, u16); 8] = [
    (3, 10),
    (0, 6),
    (0, 4),
    (3, 1),
    (0, 3),
    (0, 2),
    (0, 1),
    (0, 0),
];

fn face_codepoints(face: &Path) -> Result<BTreeSet<u32>> {
    let data = std::fs::read(face)?;
    let parsed = ttf_parser::Face::parse(&data, 0)?;
    let Some(cmap) = parsed.tables().cmap else {
        bail!("{} carries no cmap table", face.display());
    };
    for (platform, encoding) in CMAP_PREFERENCES {
        for subtable in cmap.subtables {
            if platform_id(subtable.platform_id) != platform || subtable.encoding_id != encoding {
                continue;
            }
            let mut codepoints = BTreeSet::new();
            subtable.codepoints(|codepoint| {
                if subtable
                    .glyph_index(codepoint)
                    .is_some_and(|glyph| glyph.0 != 0)
                {
                    codepoints.insert(codepoint);
                }
            });
            return Ok(codepoints);
        }
    }
    bail!("{} carries no Unicode cmap subtable", face.display())
}

fn platform_id(platform: ttf_parser::PlatformId) -> u16 {
    match platform {
        ttf_parser::PlatformId::Unicode => 0,
        ttf_parser::PlatformId::Macintosh => 1,
        ttf_parser::PlatformId::Iso => 2,
        ttf_parser::PlatformId::Windows => 3,
        ttf_parser::PlatformId::Custom => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::super::shared::content_label;
    use super::*;

    #[test]
    fn code_tabs_become_two_column_stops() {
        assert_eq!(
            code_display("\tif x {\n\t\treturn;\n\t}"),
            "  if x {\n    return;\n  }"
        );
        assert_eq!(code_display("a\tb\nab\tc"), "a b\nab  c");
        assert_eq!(code_display("x\u{a0}y"), "x y");
    }

    #[test]
    fn sup_and_sub_tags_print_as_script_characters() {
        let doc = parse_publication_document(
            "---\ntitle: T\n---\nUp to 2<sup>63</sup> − 2<sup>16</sup> − 1 bytes; d<sub>2027</sub> and x<sup>n+k</sup>.\n",
        )
        .unwrap();
        let text = format!("{doc:?}");
        assert!(text.contains("Text(\"\u{2076}\u{b3}\")"), "{text}");
        assert!(
            text.contains("Text(\"\u{2082}\u{2080}\u{2082}\u{2087}\")"),
            "{text}"
        );
        assert!(text.contains("Text(\"^(n+k)\")"), "{text}");
        assert!(text.contains("Text(\" - 2\")"), "{text}");
        assert!(!text.contains("<su"), "{text}");
    }

    #[test]
    fn angle_bracket_words_in_prose_print_as_text() {
        let doc =
            parse_publication_document("---\ntitle: T\n---\nOne */<service-name>/mcp* endpoint.\n")
                .unwrap();
        assert!(format!("{doc:?}").contains("<service-name>"), "{doc:?}");
    }

    #[test]
    fn a_null_label_loads_as_null_and_falls_back() {
        for spelling in ["~", "null"] {
            let (meta, body) =
                split_frontmatter(&format!("---\nlabel: {spelling}\ntitle: T\n---\nBody\n"))
                    .unwrap_or_else(|e| panic!("{spelling}: {e:#}"));
            assert_eq!(meta.get("label"), Some(&Value::Null), "{spelling}");
            assert_eq!(meta.get("title"), Some(&Value::from("T")), "{spelling}");
            assert_eq!(body, "Body\n");
            assert_eq!(
                content_label("en", &meta, "verbatim"),
                content_label("en", &Mapping::new(), "verbatim")
            );
        }
    }
}
