use anyhow::Result;
use clap::{Parser, Subcommand};
use mag::{
    anchors, art, book, capture, cards, gate, group, kind, observe, plan_cmd, print_cmd, produce,
    publish, render, site, sourcecodes, translate,
};
use std::path::Path;
use std::time::Instant;

#[derive(Parser)]
#[command(name = "mag", about = "sources in, edition content out")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Check an edition's plan.yaml: every source it references has a record and article (no model call, no writes).
    /// `mag capture` writes the plan rows; edit plan.yaml by hand to merge or retitle them.
    Plan(plan_cmd::PlanArgs),
    /// Capture a source: fetch the page, transcribe it verbatim through one
    /// fidelity-gated model call, download media, update sources.md, and
    /// record it in the edition's plan.yaml (own row, or --article to join one)
    Capture(capture::CaptureArgs),
    /// Pool the plan rows of the given editions and regroup them into themed issues through one
    /// gated model call (every row placed once, issue sizes bounded); rewrites each plan.yaml
    Group(group::GroupArgs),
    /// Sort an edition's plan rows into technique, model_launch, think_piece, or news (one fable
    /// judge that must quote the page, opus if fable fails); --apply sets each row's content_mode
    Classify(kind::ClassifyArgs),
    /// Standalone model cards: write a card from library sources, generate and pick its art, and lay out printable card sheets with the brand pattern back
    Cards(cards::CardsArgs),
    /// Side tool, not an edition step: ingest a whole book and distill the ideas a friend who read it would tell you, as an A5 PDF
    Book(book::BookArgs),
    /// Produce a printable, self-contained HTML version of a blog post: keep
    /// the page's own style, content, and images; strip site chrome, scripts,
    /// players, and other unprintable parts (no model call)
    Print(print_cmd::PrintArgs),
    /// Produce an edition from a plan.yaml
    Produce(produce::ProduceArgs),
    /// Translate a run's accepted pieces to Spanish
    Translate(translate::TranslateArgs),
    /// Generate art candidate rounds for an edition (human selects)
    Art(art::ArtArgs),
    /// Generate cast model-sheet candidates for an art direction (no brief-writer call;
    /// human approves by pointing the cast's `reference:` at the chosen variant)
    CastSheet(art::CastSheetArgs),
    /// Judge an edition's generated candidates against the cast canon and the house style (advisory:
    /// writes cast-check.yaml and style-check.yaml into the round, judges scene integrity, badges OFF-MODEL, OFF-STYLE, and BROKEN in the showcase)
    CastCheck(art::CastCheckArgs),
    /// Judge image files with the art gates promote runs: house style against the model sheet
    /// (two haiku judges) and, with --integrity, broken hands, duplicated characters, and impossible
    /// scenes (two opus judges, either rejects)
    ArtCheck(gate::ArtCheckArgs),
    /// Write editions/<edition>/source-codes: one QR SVG per source for the web
    /// edition and codes.json with the print fit (run after picking opener art, before render)
    SourceCodes(sourcecodes::SourceCodesArgs),
    /// Re-anchor an edition's figures to the headings of its newest complete run (one cheap model
    /// call per article with unresolved anchors; patches edition.yaml in place)
    Anchors(anchors::AnchorsArgs),
    /// Render an edition through Typst
    Render(render::RenderArgs),
    /// Build the public static website from the editions listed in magazine.toml [site]
    Site(site::SiteArgs),
    /// Package one language of an edition as an EPUB 3 for Apple Books and other e-readers
    Epub(site::epub::EpubArgs),
    /// Upload an approved edition PDF (and EPUB) to the issue GitHub Release and record the links in editions/<edition>/publish.yaml
    Publish(publish::PublishArgs),
    /// Inspect pipeline cost, timing, retries, art waste, and gate rejections across historical runs and .magazine/events.jsonl
    Stats(observe::StatsArgs),
}

fn cmd_meta(cmd: &Cmd) -> (&'static str, Option<String>) {
    match cmd {
        Cmd::Plan(a) => ("plan", Some(a.edition.clone())),
        Cmd::Capture(a) => ("capture", a.edition.clone()),
        Cmd::Group(a) => ("group", a.editions.first().cloned()),
        Cmd::Classify(a) => ("classify", Some(a.edition.clone())),
        Cmd::Cards(_) => ("cards", None),
        Cmd::Book(_) => ("book", None),
        Cmd::Print(_) => ("print", None),
        Cmd::Produce(a) => (
            "produce",
            a.plan
                .parent()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned()),
        ),
        Cmd::Translate(a) => (
            "translate",
            a.run_dir
                .parent()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned()),
        ),
        Cmd::Art(a) => ("art", Some(a.edition.clone())),
        Cmd::CastSheet(_) => ("cast-sheet", None),
        Cmd::CastCheck(a) => ("cast-check", Some(a.edition.clone())),
        Cmd::ArtCheck(_) => ("art-check", None),
        Cmd::SourceCodes(a) => ("source-codes", Some(a.edition.clone())),
        Cmd::Anchors(a) => ("anchors", Some(a.edition.clone())),
        Cmd::Render(a) => ("render", a.edition.clone()),
        Cmd::Site(_) => ("site", None),
        Cmd::Epub(a) => ("epub", Some(a.edition.clone())),
        Cmd::Publish(a) => ("publish", Some(a.edition.clone())),
        Cmd::Stats(_) => ("stats", None),
    }
}

fn main() {
    match run(Cli::parse()) {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("error: {e:#}");
            std::process::exit(1);
        }
    }
}

fn dispatch(cmd: Cmd) -> Result<i32> {
    match cmd {
        Cmd::Plan(args) => plan_cmd::run(&args),
        Cmd::Capture(args) => capture::run(&args),
        Cmd::Group(args) => group::run(&args),
        Cmd::Classify(args) => kind::run(&args),
        Cmd::Cards(args) => cards::run(&args),
        Cmd::Book(args) => book::run(&args),
        Cmd::Print(args) => print_cmd::run(&args),
        Cmd::Produce(args) => produce::run(&args),
        Cmd::Translate(args) => translate::run(&args),
        Cmd::Art(args) => art::run(&args),
        Cmd::CastSheet(args) => art::cast_sheet_run(&args),
        Cmd::CastCheck(args) => art::cast_check_run(&args),
        Cmd::ArtCheck(args) => gate::art_check_run(&args),
        Cmd::SourceCodes(args) => sourcecodes::run(&args),
        Cmd::Anchors(args) => anchors::run(&args),
        Cmd::Render(args) => render::run(&args),
        Cmd::Site(args) => site::run(&args),
        Cmd::Epub(args) => site::epub::run(&args),
        Cmd::Publish(args) => publish::run(&args),
        Cmd::Stats(args) => observe::run(&args),
    }
}

fn run(cli: Cli) -> Result<i32> {
    if !Path::new("prompts").is_dir() {
        anyhow::bail!(
            "must run from the repo root: no ./prompts directory found in the current directory"
        );
    }
    let (name, edition) = cmd_meta(&cli.cmd);
    let track = name != "stats";
    if track {
        observe::init(name, edition);
    }
    let started = Instant::now();
    let result = dispatch(cli.cmd);
    if track {
        let secs = started.elapsed().as_secs_f64();
        match &result {
            Ok(code) => observe::record_cmd(secs, *code, None),
            Err(e) => observe::record_cmd(secs, 1, Some(&format!("{e:#}"))),
        }
    }
    result
}
