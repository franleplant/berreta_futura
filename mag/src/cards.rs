use crate::caller::{write_atomic, Caller, ModelSpec};
use crate::eval::Leaderboard;
use crate::model::shared::read_spec;
use crate::model::spec::{CardRow, SourceRecord};
use crate::modelcard::{self, Card, EvalScore};
use crate::render::{latest_complete_run, resolve_field};
use crate::typeset::content::{string_literal, File, Tree};
use crate::typeset::cover::literal;
use crate::typeset::template::{self, card_png, BOOK_TEMPLATE_TYP};
use crate::typeset::world::Sources;
use crate::util::read;
use anyhow::{bail, ensure, Context, Result};
use std::path::{Path, PathBuf};

const CARDS_DIR: &str = "cards";
const CARD_SHEET_TYP: &str = include_str!("../assets/typeset/card-sheet.typ");
const ART_SIZE: &str = "1536x1024";

#[derive(clap::Args)]
pub struct CardsArgs {
    #[command(subcommand)]
    cmd: CardsCmd,
}

#[derive(clap::Subcommand)]
enum CardsCmd {
    #[command(
        about = "Write cards/<slug>/card.json from library sources through the gated card writer (the same call mag produce makes for a model_card row)"
    )]
    Write {
        slug: String,
        #[arg(
            long = "source",
            required = true,
            help = "Library source id; repeat for more sources"
        )]
        sources: Vec<String>,
        #[arg(long, default_value = "opus")]
        model: String,
        #[arg(
            long,
            help = "The model this card is for, when the post launches more than one (default: its most capable)"
        )]
        name: Option<String>,
    },
    #[command(
        about = "Generate card art candidates for cards/<slug> (one per brief) and a preview sheet of each one set in the card; --pick promotes one to cards/<slug>/art.jpg"
    )]
    Art {
        slug: String,
        #[arg(long = "gen-cmd", default_value = crate::art::DEFAULT_GEN_CMD)]
        gen_cmd: String,
        #[arg(long, default_value_t = 1, help = "Candidates per art brief")]
        variants: u32,
        #[arg(long, help = "Candidate to promote, e.g. 2-v1 for brief 2 variant 1")]
        pick: Option<String>,
        #[arg(
            long,
            help = "Rewrite only the art briefs from the card (gated call), leaving every other field alone, then generate"
        )]
        rebrief: bool,
        #[arg(long, default_value = "opus", help = "Model for --rebrief")]
        model: String,
    },
    #[command(
        about = "Lay out cards three to an A4 landscape sheet, each sheet followed by the all-over brand pattern for its back (print duplex, short edge; the back needs no alignment)"
    )]
    Sheet {
        #[arg(
            required_unless_present = "all",
            help = "<slug> or <card.json>, optionally :<art image> to override the art; a card may repeat"
        )]
        entries: Vec<String>,
        #[arg(
            long,
            conflicts_with = "entries",
            help = "Every card with picked art: edition cards by edition id, then cards/<slug>; a model on two cards prints once"
        )]
        all: bool,
        #[arg(
            long,
            help = "Output PDF (default: output/cards/<first slug>-sheet.pdf, or output/cards/all-sheet.pdf)"
        )]
        out: Option<PathBuf>,
        #[arg(
            long,
            help = "Print each card's art file name under it, to tell candidates apart"
        )]
        labels: bool,
    },
    #[command(
        about = "Fetch canonical Artificial Analysis Intelligence Index scores into card.json and refresh any rendered edition card PNG"
    )]
    Eval {
        #[arg(
            required_unless_present = "all",
            help = "<slug> or <card.json> to update"
        )]
        entries: Vec<String>,
        #[arg(
            long,
            conflicts_with = "entries",
            help = "Update every edition card (latest complete run) and standalone cards/<slug>/card.json"
        )]
        all: bool,
        #[arg(
            long,
            help = "Override the Artificial Analysis release slug (only with a single target)"
        )]
        slug: Option<String>,
    },
}

pub fn run(args: &CardsArgs) -> Result<i32> {
    match &args.cmd {
        CardsCmd::Write {
            slug,
            sources,
            model,
            name,
        } => write(slug, sources, model, name.as_deref()),
        CardsCmd::Art {
            slug,
            gen_cmd,
            variants,
            pick,
            rebrief,
            model,
        } => match pick {
            Some(name) => promote(slug, name),
            None => {
                if *rebrief {
                    rewrite_briefs(slug, model)?;
                }
                art(slug, gen_cmd, *variants)
            }
        },
        CardsCmd::Sheet {
            entries,
            all,
            out,
            labels,
        } => {
            let (cards, stem) = match all {
                true => (every_card(Path::new("."))?, "all".to_string()),
                false => (
                    entries.iter().map(|e| entry(e)).collect::<Result<_>>()?,
                    entries[0]
                        .split(':')
                        .next()
                        .map_or("cards".into(), |first| {
                            Path::new(first)
                                .file_stem()
                                .map_or("cards".into(), |s| s.to_string_lossy().into_owned())
                        }),
                ),
            };
            ensure!(!cards.is_empty(), "no card has picked art yet");
            let unique = cards.len();
            let cards = filled(&cards);
            let out = out
                .clone()
                .unwrap_or_else(|| PathBuf::from(format!("output/cards/{stem}-sheet.pdf")));
            sheet(&cards, &out, &site()?, *labels)?;
            println!(
                "sheet: {} ({unique} cards, {} repeated to fill the last sheet, {} pages)",
                out.display(),
                cards.len() - unique,
                cards.len() / 3 * 2
            );
            println!("next: print it duplex, flip on the short edge, and trim at the crop marks");
            Ok(0)
        }
        CardsCmd::Eval { entries, all, slug } => eval_cmd(entries, *all, slug.as_deref()),
    }
}

struct Found {
    from: String,
    json: PathBuf,
    card: Card,
    art: Option<PathBuf>,
    png: Option<PathBuf>,
    dateline: Option<String>,
}

fn every_card(root: &Path) -> Result<Vec<Entry>> {
    let found = all_found(root)?;
    let key = |f: &Found| {
        f.card
            .model_id
            .clone()
            .unwrap_or_else(|| f.card.name.clone())
            .to_lowercase()
    };
    let winner = |f: &Found| {
        let same = |g: &&Found| key(g) == key(f);
        let pick = found.iter().filter(same).find(|g| g.art.is_some());
        pick.or_else(|| found.iter().find(same))
            .map(|g| g.from.as_str())
    };
    let mut entries = Vec::new();
    for f in &found {
        match (winner(f).filter(|w| *w != f.from), &f.art) {
            (Some(w), _) => println!("  dup {}: {} prints from {w}", f.from, f.card.name),
            (None, None) => println!("  skip {}: {} has no picked art", f.from, f.card.name),
            (None, Some(art)) => {
                println!("  card {}: {}", f.from, f.card.name);
                entries.push(Entry {
                    card: f.card.clone(),
                    art: std::path::absolute(art)?,
                });
            }
        }
    }
    Ok(entries)
}

fn dirs(parent: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = read
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

#[derive(serde::Deserialize)]
struct CardsOnly {
    editorial: Option<serde_norway::Value>,
    #[serde(default)]
    articles: Vec<ArticleCards>,
}

#[derive(serde::Deserialize)]
struct ArticleCards {
    id: String,
    #[serde(default)]
    source_ids: Vec<String>,
    #[serde(default)]
    cards: Vec<CardRow>,
}

fn source_dateline(root: &Path, source_ids: &[String]) -> Option<String> {
    let newest = source_ids
        .iter()
        .filter_map(|id| {
            let path = root.join("library/sources").join(id).join("record.yaml");
            read_spec::<SourceRecord>(&path).ok()
        })
        .filter_map(|record| record.published_at)
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .max()?;
    let parts: Vec<&str> = newest.split('-').collect();
    if parts.len() < 2 {
        return Some(parts[0].to_string());
    }
    Some(format!("{} {}", parts[0], parts[1]))
}

fn edition_cards(root: &Path, dir: &Path) -> Result<Vec<Found>> {
    let yaml = dir.join("edition.yaml");
    if !yaml.is_file() {
        return Ok(Vec::new());
    }
    let spec: CardsOnly = read_spec(&yaml)?;
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let rel = Path::new("editions").join(name.as_ref());
    let ids: Vec<String> = spec.articles.iter().map(|a| a.id.clone()).collect();
    let run = latest_complete_run(dir, &ids, spec.editorial.is_some());
    let resolve = |raw: &str| root.join(resolve_field(raw, &rel));
    let mut found = Vec::new();
    for article in &spec.articles {
        let dateline = source_dateline(root, &article.source_ids);
        for (n, row) in article.cards.iter().enumerate() {
            let json = run.as_ref().map_or_else(
                || resolve(&row.path),
                |run| {
                    run.join("articles")
                        .join(&article.id)
                        .join(modelcard::card_file(n))
                },
            );
            let stem = modelcard::card_stem(&article.id, n);
            let art = row
                .art_path
                .as_deref()
                .filter(|p| !p.trim().is_empty() && *p != "TODO");
            let png = Some(dir.join("cards").join(format!("{stem}.png"))).filter(|p| p.is_file());
            found.push(Found {
                from: format!("{name} {stem}"),
                card: load(&json)?,
                json,
                art: art.map(resolve).filter(|p| p.is_file()),
                png,
                dateline: dateline.clone(),
            });
        }
    }
    Ok(found)
}

fn standalone_card(dir: &Path) -> Result<Option<Found>> {
    let json = dir.join("card.json");
    if !json.is_file() {
        return Ok(None);
    }
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    Ok(Some(Found {
        from: format!("{CARDS_DIR}/{name}"),
        card: load(&json)?,
        json,
        art: Some(dir.join("art.jpg")).filter(|p| p.is_file()),
        png: None,
        dateline: None,
    }))
}

fn card_dir(slug: &str) -> Result<PathBuf> {
    crate::util::safe_slug(slug, "card slug")?;
    Ok(Path::new(CARDS_DIR).join(slug))
}

fn load(path: &Path) -> Result<Card> {
    serde_json::from_str(&read(path)?).with_context(|| format!("parsing {}", path.display()))
}

fn write(slug: &str, sources: &[String], model: &str, name: Option<&str>) -> Result<i32> {
    let dir = card_dir(slug)?;
    std::fs::create_dir_all(&dir)?;
    write_atomic(dir.join("sources.txt"), sources.join("\n") + "\n")?;
    let text = source_text(sources)?;
    let caller = Caller::new(&dir);
    let mut card = modelcard::write_card(
        &caller,
        &format!("{slug} card"),
        &ModelSpec::parse(model)?,
        &text,
        name,
    )?;
    let eval_note =
        match crate::eval::attach(&mut card, crate::eval::fetch_leaderboard().ok().as_ref()) {
            Some(ev) => format!(" ({} {})", ev.score, ev.index),
            None => format!(" (not yet on AA; run `mag cards eval {slug}` once listed)"),
        };
    let path = dir.join("card.json");
    write_atomic(&path, serde_json::to_string_pretty(&card)? + "\n")?;
    let gaps = modelcard::missing(&card);
    println!("card: {}{eval_note}", path.display());
    if !gaps.is_empty() {
        println!(
            "  still missing {}; capture a lab page that states it with `mag capture <url> --library-only` and pass it as another --source",
            gaps.join(", ")
        );
    }
    println!("next: mag cards art {slug}");
    Ok(0)
}

fn source_text(ids: &[String]) -> Result<String> {
    Ok(ids
        .iter()
        .map(|id| read(&Path::new("library/sources").join(id).join("article.md")))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .chain([modelcard::chart_text(ids)])
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n"))
}

fn rewrite_briefs(slug: &str, model: &str) -> Result<()> {
    let dir = card_dir(slug)?;
    let path = dir.join("card.json");
    let mut card = load(&path)?;
    let ids: Vec<String> = read(&dir.join("sources.txt"))?
        .lines()
        .map(str::to_string)
        .filter(|l| !l.is_empty())
        .collect();
    card.art_briefs = modelcard::write_briefs(
        &Caller::new(&dir),
        &format!("{slug} art"),
        &ModelSpec::parse(model)?,
        &card,
        &source_text(&ids)?,
    )?;
    write_atomic(&path, serde_json::to_string_pretty(&card)? + "\n")?;
    let seeds = modelcard::art_seeds()?;
    for (n, brief) in card.art_briefs.iter().enumerate() {
        let seed = seeds
            .get(n / modelcard::SEED_PROMPTS)
            .map_or("", |s| s.0.as_str());
        println!("  {} ({seed}): {brief}", n + 1);
    }
    Ok(())
}

fn shelve(candidates: &Path) -> Result<()> {
    let old: Vec<PathBuf> = std::fs::read_dir(candidates)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    if old.is_empty() {
        return Ok(());
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let shelf = candidates.join(format!("earlier-{stamp}"));
    std::fs::create_dir_all(&shelf)?;
    for path in old {
        if let Some(name) = path.file_name() {
            std::fs::rename(&path, shelf.join(name))?;
        }
    }
    println!("earlier candidates: {}", shelf.display());
    Ok(())
}

fn art(slug: &str, gen_cmd: &str, variants: u32) -> Result<i32> {
    let dir = card_dir(slug)?;
    let card = load(&dir.join("card.json"))?;
    let candidates = dir.join("candidates");
    std::fs::create_dir_all(&candidates)?;
    shelve(&candidates)?;
    let cmd = crate::art::expand_placeholders(gen_cmd)?;
    let jobs: Vec<(String, PathBuf, String)> = card
        .art_briefs
        .iter()
        .enumerate()
        .flat_map(|(n, brief)| {
            let candidates = &candidates;
            (1..=variants).map(move |v| {
                let name = format!("{}-v{v}", n + 1);
                let prompt = modelcard::art_prompt(brief);
                (name.clone(), candidates.join(format!("{name}.png")), prompt)
            })
        })
        .collect();
    let results: Vec<(String, Result<(), String>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = jobs
            .iter()
            .map(|(name, out, prompt)| {
                let env = [
                    ("MAG_PROMPT", prompt.clone()),
                    ("MAG_OUT", out.to_string_lossy().into_owned()),
                    ("MAG_REF", String::new()),
                    ("MAG_SIZE", ART_SIZE.to_string()),
                ];
                let cmd = &cmd;
                scope.spawn(move || (name.clone(), crate::art::run_gen_command(cmd, &env, out)))
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a generator thread panicked"))
            .collect()
    });
    for (name, result) in &results {
        println!(
            "  {name}: {}",
            result.as_ref().map_or_else(Clone::clone, |()| "ok".into())
        );
    }
    let made: Vec<&str> = results
        .iter()
        .filter(|(_, r)| r.is_ok())
        .map(|(name, _)| name.as_str())
        .collect();
    ensure!(!made.is_empty(), "no candidate was generated");
    let preview = candidates.join("showcase.html");
    write_atomic(&preview, art_page(slug, &made))?;
    std::process::Command::new("open")
        .arg(&preview)
        .status()
        .ok();
    println!(
        "preview: {} (candidates in order: {})",
        preview.display(),
        results
            .iter()
            .filter(|(_, r)| r.is_ok())
            .map(|(n, _)| n.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!("next: mag cards art {slug} --pick <candidate>, or --rebrief for new ideas");
    Ok(0)
}

fn art_page(slug: &str, names: &[&str]) -> String {
    let safe = crate::util::escape_html(slug);
    let figures: String = names
        .iter()
        .map(|n| {
            let esc = crate::util::escape_html(n);
            format!("<figure><img src=\"{esc}.png\"><figcaption>{esc}</figcaption></figure>")
        })
        .collect();
    format!(
        "<!doctype html><meta charset=\"utf-8\"><title>{safe} art</title><style>body{{margin:24px;background:#1b1b1b;color:#eee;font:600 20px system-ui}}main{{display:grid;grid-template-columns:repeat(auto-fit,minmax(420px,1fr));gap:24px}}figure{{margin:0}}img{{width:100%;display:block;border-radius:6px}}figcaption{{padding:8px 0}}</style><h1>{safe}</h1><main>{figures}</main>"
    )
}

fn promote(slug: &str, name: &str) -> Result<i32> {
    crate::util::safe_slug(name, "candidate")?;
    let dir = card_dir(slug)?;
    let candidate = dir.join("candidates").join(format!("{name}.png"));
    ensure!(candidate.exists(), "no candidate {}", candidate.display());
    let art = dir.join("art.jpg");
    crate::typeset::art::write_jpeg(&candidate, &art)?;
    println!("art: {}", art.display());
    println!("next: mag cards sheet {slug}");
    Ok(0)
}

#[derive(Clone)]
struct Entry {
    card: Card,
    art: PathBuf,
}

fn entry(spec: &str) -> Result<Entry> {
    let (card_part, art) = match spec.split_once(':') {
        Some((card, art)) => (card, Some(PathBuf::from(art))),
        None => (spec, None),
    };
    let (json, default_art) = if card_part.ends_with(".json") {
        (PathBuf::from(card_part), None)
    } else {
        let dir = card_dir(card_part)?;
        (dir.join("card.json"), Some(dir.join("art.jpg")))
    };
    let art = art
        .or(default_art)
        .with_context(|| format!("{spec}: a card.json path needs :<art image>"))?;
    if !art.exists() {
        bail!(
            "{spec}: no art at {}; pick one with mag cards art",
            art.display()
        );
    }
    Ok(Entry {
        card: load(&json)?,
        art: std::path::absolute(&art)?,
    })
}

fn site() -> Result<String> {
    Ok(crate::render::magazine_toml(Path::new("."))?
        .get("site")
        .and_then(|s| s.get("base_url"))
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
        .trim_start_matches("https://")
        .trim_end_matches('/')
        .to_string())
}

fn filled(cards: &[Entry]) -> Vec<Entry> {
    let size = cards.len().div_ceil(3) * 3;
    cards.iter().cycle().take(size).cloned().collect()
}

fn sheet(entries: &[Entry], out: &Path, site: &str, labels: bool) -> Result<()> {
    let labs = crate::util::assets_dir().join("labs");
    let items = entries
        .iter()
        .map(|e| {
            let label = e
                .art
                .file_stem()
                .filter(|_| labels)
                .map_or("none".into(), |s| string_literal(&s.to_string_lossy()));
            Ok(format!(
                "(card: {}, art: {}, date: none, label: {label})",
                literal(&serde_json::to_value(&e.card)?),
                string_literal(&e.art.to_string_lossy())
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let source = format!(
        "{CARD_SHEET_TYP}\n#card-sheet(({},), labs: {}, site: {})\n",
        items.join(", "),
        string_literal(&labs.to_string_lossy()),
        string_literal(site)
    );
    let tree = Tree {
        files: vec![File {
            path: "main.typ".to_string(),
            source,
        }],
        ..Tree::default()
    };
    let roots: Vec<PathBuf> = entries
        .iter()
        .filter_map(|e| e.art.parent().map(Path::to_path_buf))
        .collect();
    let world =
        Sources::new(&tree, BOOK_TEMPLATE_TYP, "#include \"/main.typ\"\n")?.allowing(&roots)?;
    let document = template::document(&world)?;
    if let Some(parent) = out.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, template::pdf(&document)?)?;
    Ok(())
}

fn all_found(root: &Path) -> Result<Vec<Found>> {
    let mut found = Vec::new();
    for dir in dirs(&root.join("editions")) {
        found.extend(edition_cards(root, &dir)?);
    }
    for dir in dirs(&root.join(CARDS_DIR)) {
        found.extend(standalone_card(&dir)?);
    }
    Ok(found)
}

fn target_from_spec(spec: &str) -> Result<Found> {
    if spec.ends_with(".json") {
        let json = PathBuf::from(spec);
        return Ok(Found {
            from: spec.to_string(),
            card: load(&json)?,
            json,
            art: None,
            png: None,
            dateline: None,
        });
    }
    let dir = card_dir(spec)?;
    let json = dir.join("card.json");
    Ok(Found {
        from: format!("{CARDS_DIR}/{spec}"),
        card: load(&json)?,
        json,
        art: Some(dir.join("art.jpg")).filter(|p| p.is_file()),
        png: None,
        dateline: None,
    })
}

fn same_eval(a: Option<&EvalScore>, b: &EvalScore) -> bool {
    a.is_some_and(|a| {
        a.index == b.index && a.score == b.score && a.effort == b.effort && a.slug == b.slug
    })
}

fn refresh_png(found: &Found, card: &Card) -> Result<bool> {
    let (Some(png), Some(art)) = (&found.png, &found.art) else {
        return Ok(false);
    };
    let abs = std::path::absolute(art)?;
    let roots: Vec<PathBuf> = abs.parent().map(Path::to_path_buf).into_iter().collect();
    let bytes = card_png(card, &abs, found.dateline.as_deref(), &roots, 300.0)?;
    std::fs::write(png, bytes)?;
    Ok(true)
}

#[derive(Debug, PartialEq)]
enum EvalOutcome {
    Updated(EvalScore, bool),
    Current(EvalScore),
    Unlisted,
}

fn apply_eval(found: &Found, board: &Leaderboard, slug: Option<&str>) -> Result<EvalOutcome> {
    let Some(ev) = board.lookup(&found.card, slug) else {
        return Ok(EvalOutcome::Unlisted);
    };
    if same_eval(found.card.eval.as_ref(), &ev) {
        return Ok(EvalOutcome::Current(ev));
    }
    let mut updated = found.card.clone();
    updated.eval = Some(ev.clone());
    write_atomic(&found.json, serde_json::to_string_pretty(&updated)? + "\n")?;
    let png = refresh_png(found, &updated)?;
    Ok(EvalOutcome::Updated(ev, png))
}

fn eval_cmd(entries: &[String], all: bool, slug: Option<&str>) -> Result<i32> {
    let targets = match all {
        true => all_found(Path::new("."))?,
        false => entries
            .iter()
            .map(|e| target_from_spec(e))
            .collect::<Result<Vec<_>>>()?,
    };
    ensure!(!targets.is_empty(), "no model cards found");
    ensure!(
        slug.is_none() || targets.len() == 1,
        "--slug can only be used with a single card target"
    );
    let board = crate::eval::fetch_leaderboard()?;
    println!(
        "eval: {} ({} scored entries, {})",
        board.index,
        board.entries.len(),
        board.fetched
    );
    let (mut updated, mut current, mut unlisted, mut pngs) = (0usize, 0usize, 0usize, 0usize);
    for target in &targets {
        match apply_eval(target, &board, slug)? {
            EvalOutcome::Updated(ev, refreshed) => {
                updated += 1;
                pngs += usize::from(refreshed);
                let effort = ev
                    .effort
                    .as_deref()
                    .map_or(String::new(), |e| format!(", {e}"));
                let png_note = if refreshed { " [png]" } else { "" };
                println!(
                    "  updated {}: {} -> {} ({}{effort}){png_note}",
                    target.from, target.card.name, ev.score, ev.index
                );
            }
            EvalOutcome::Current(ev) => {
                current += 1;
                println!(
                    "  current {}: {} ({} {})",
                    target.from, target.card.name, ev.score, ev.index
                );
            }
            EvalOutcome::Unlisted => {
                unlisted += 1;
                println!(
                    "  unlisted {}: {} (not on Artificial Analysis)",
                    target.from, target.card.name
                );
            }
        }
    }
    println!(
        "summary: {updated} updated, {current} current, {unlisted} unlisted, {pngs} PNGs refreshed"
    );
    println!("next: mag cards sheet --all (and `mag site` after committing)");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_takes_edition_then_standalone_cards_with_art_once_per_model() {
        let root = std::env::temp_dir().join(format!("mag-cards-all-{}", std::process::id()));
        let put = |path: &str, text: &str| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        let card = |name: &str, id: &str| {
            format!(
                r#"{{"name": "{name}", "model_id": "{id}", "lab": "Anthropic", "cost": [], "type_line": {{"kind": "Frontier Model", "roles": []}}, "traits": [], "effort": null, "advice": [], "strength": null, "weakness": null, "resistance": null, "benchmark": null, "flavor": null, "released": null}}"#
            )
        };
        put("editions/900/edition.yaml", "articles:\n- id: launch\n  cards:\n  - path: editions/900/articles/launch.card.json\n    art_path: editions/900/art/picks/one.jpg\n  - path: editions/900/articles/launch.card-2.json\n    art_path: TODO\n");
        put("editions/900/run-1/articles/launch/final.md", "text\n");
        put(
            "editions/900/run-1/articles/launch/card.json",
            &card("Ed One", "ed-one"),
        );
        put(
            "editions/900/run-1/articles/launch/card-2.json",
            &card("Twin", "twin"),
        );
        put("editions/900/art/picks/one.jpg", "jpg");
        put("cards/a-twin/card.json", &card("Twin", "twin"));
        put("cards/a-twin/art.jpg", "jpg");
        put("cards/b-bare/card.json", &card("Bare", "bare"));
        put("cards/c-again/card.json", &card("Ed One", "ED-ONE"));
        put("cards/c-again/art.jpg", "jpg");
        let picked: Vec<(String, PathBuf)> = every_card(&root)
            .unwrap()
            .into_iter()
            .map(|e| (e.card.name, e.art))
            .collect();
        assert_eq!(
            picked,
            vec![
                ("Ed One".into(), root.join("editions/900/art/picks/one.jpg")),
                ("Twin".into(), root.join("cards/a-twin/art.jpg")),
            ],
            "the edition card first, the art-less edition twin replaced by its standalone, the art-less card skipped, the later duplicate dropped"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn four_cards_print_as_two_sheets_each_followed_by_its_pattern_back() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let card: Card = serde_json::from_str(r#"{"name": "Example 2", "model_id": "example-2", "lab": "Anthropic", "cost": [{"label": "in", "value": "$4"}], "type_line": {"kind": "Frontier Model", "roles": ["Coder"]}, "traits": ["Asks before acting."], "effort": null, "advice": [], "strength": null, "weakness": null, "resistance": null, "benchmark": null, "flavor": null, "released": "2026-10-12", "art_briefs": []}"#).unwrap();
        let art = root.join("tests/typeset_fixtures/media/landscape.png");
        let entries: Vec<Entry> = (0..4)
            .map(|_| Entry {
                card: card.clone(),
                art: art.clone(),
            })
            .collect();
        let out = std::env::temp_dir().join(format!("mag-card-sheet-{}.pdf", std::process::id()));
        sheet(&entries, &out, "example.org", true).unwrap();
        let pdf = lopdf::Document::load(&out).unwrap();
        let sizes: Vec<(i64, i64)> = pdf
            .get_pages()
            .values()
            .map(|id| {
                let page = pdf.get_dictionary(*id).unwrap();
                let media = page.get(b"MediaBox").unwrap().as_array().unwrap();
                let pt = |o: &lopdf::Object| {
                    o.as_float()
                        .map(f64::from)
                        .or_else(|_| o.as_i64().map(|i| i as f64))
                        .unwrap()
                        .round() as i64
                };
                (pt(&media[2]), pt(&media[3]))
            })
            .collect();
        assert_eq!(
            sizes,
            vec![(842, 595); 4],
            "front, back, front, back, all A4 landscape"
        );
        std::fs::remove_file(&out).unwrap();
    }

    #[test]
    fn apply_eval_writes_once_stays_idempotent_and_skips_unlisted() {
        let dir = std::env::temp_dir().join(format!("mag-cards-eval-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let json = dir.join("card.json");
        let card: Card = serde_json::from_str(r#"{"name": "Example 2", "model_id": "example-2", "lab": "Anthropic", "cost": [], "type_line": {"kind": "Frontier Model", "roles": []}, "traits": [], "effort": null, "advice": [], "strength": null, "weakness": null, "resistance": null, "benchmark": null, "flavor": null, "released": null}"#).unwrap();
        write_atomic(&json, serde_json::to_string_pretty(&card).unwrap() + "\n").unwrap();
        let board = Leaderboard {
            index: "AA Index v5.0.2".into(),
            fetched: "2026-12-06".into(),
            entries: vec![crate::eval::Entry {
                release_slug: "example-2".into(),
                release_name: "Example 2".into(),
                suffix: Some("Max".into()),
                deprecated: false,
                intelligence_index: 61.54,
            }],
        };
        let found = Found {
            from: "cards/example-2".into(),
            json: json.clone(),
            card,
            art: None,
            png: None,
            dateline: None,
        };
        let first = apply_eval(&found, &board, None).unwrap();
        assert!(matches!(first, EvalOutcome::Updated(ref e, false) if e.score == "61.5"));
        let reloaded = Found {
            card: load(&json).unwrap(),
            ..found
        };
        let later = Leaderboard {
            fetched: "2026-12-07".into(),
            ..board.clone()
        };
        assert!(matches!(
            apply_eval(&reloaded, &later, None).unwrap(),
            EvalOutcome::Current(ref e) if e.score == "61.5"
        ));
        let ghost = Found {
            card: Card {
                name: "Unlisted 9".into(),
                model_id: Some("unlisted-9".into()),
                ..Card::default()
            },
            ..reloaded
        };
        assert_eq!(
            apply_eval(&ghost, &board, None).unwrap(),
            EvalOutcome::Unlisted
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
