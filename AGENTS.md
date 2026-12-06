# Magazine project guidance

This repository captures articles, rewrites them, and produces a printable A5
magazine (Berreta Futura). Keep it simple: capture text and images, write,
render. No provenance bundles, no pinning, no bookkeeping beyond small record
files.

## Pipeline

- `mag` (Rust, in `mag/`) is the CLI; build with `cargo build` and run from the
  repo root. Subcommands: `capture`, `plan`, `produce`, `translate`, `art`,
  `cast-sheet`, `cast-check`, `source-codes`, `anchors`, `render`, `epub`,
  `site`, `publish`, `stats`, plus standalone side tools `cards`, `print`, and
  `book`. Run `mag <cmd> --help` for flags.
- The pipeline leads: every step prints the next command when it finishes.
  Follow that, not a previous edition. If a step leaves you guessing what comes
  next, fix its output in code rather than documenting the gap here.
- Standard issue flow:
  1. `mag capture <url> [--edition NNN] [--article <id>] [--mode <mode>] [--html <file>]`
  2. `mag produce editions/NNN/plan.yaml [--resume <run>] [--only <ids>] [--rewrite]`
  3. Edit `editions/NNN/edition.yaml` (curate figures, check titles/bylines/notes;
     run `mag anchors NNN` if any figure anchor misses a heading)
  4. `mag art NNN` (default `--gen-cmd tools/imagegen`, `--candidates 2` for
     openers/tails; covers, endpapers, closing plates, and cards make 1 variant
     per brief)
  5. Art selection: the agent always picks openers, tails, and closing plates
     itself; the human editor picks cover, endpaper, and card art in
     `art/showcase.html` and gives final approval on everything
  6. `mag art NNN --promote` -> `mag art NNN --only endpaper` (after cover pick)
     -> pick and `--promote` again
  7. `mag render NNN` (Typst in Rust, `mag/src/typeset/`, no Python and no model
     calls; `--no-legibility` skips tesseract figure checks)
  8. `mag publish NNN --pdf <reader.pdf>` (uploads reader PDF, EPUB, Kindle
     `.mobi`, and `-a4-booklet.zip` to GitHub Release `issue-NNN` via `gh` and
     writes `editions/NNN/publish.yaml`)
  9. `mag site` (rebuilds committed `site/` from `magazine.toml` `[site] editions`,
     reading each edition's newest git-tracked complete run via
     `.magazine/site-head`; `--check` verifies no drift). After pushing `site/`,
     run `uv run tools/deploy.py` (`deploy/web/README.md`).
- Standalone side tools (not edition steps):
  - `mag cards`: standalone model cards (`write`, `art`, `eval [--all]`, `sheet [--all]`).
  - `mag print <url>`: reader-mode single-post PDF via headless Chrome.
  - `mag book`: whole-book digest (`ingest`, `distill`, `write`, `render`, `print`).
  - `tools/*.py` (`letter.py`, `coverproof.py`, `compare.py`, `read.py`,
    `logo.py`, `deploy.py`, etc.) are standalone scripts; `mag` never calls them
    (except `tools/imagegen` as default `--gen-cmd`).
- Observability: every `mag` command, model call attempt (including gate
  rejections, transport errors, and timeouts), and image generation appends to
  `.magazine/events.jsonl`. Inspect historical runs and live telemetry with
  `mag stats [edition] [--gates] [--slow] [--json]`.
- Prompts live in `prompts/`. The writer prompts are hand-tested; do not bolt
  extra instructions or style packs onto writer calls.

## Sources and editions

- Captured sources live in `library/sources/<id>/` (`record.yaml`, verbatim
  `article.md`, and original-resolution `media/`). Never replace a source's text
  with an unlabeled summary; keep wording, structure, and headings, drop chrome.
  For curl-blocked or JS-rendered pages (CACM, X, login walls), capture the DOM
  in a browser and pass `--html <file>`. PDFs are transcribed directly without a
  model call. Use `--library-only` when capturing outside an edition plan, and
  `--refresh <id>` to re-transcribe in place.
- Edition membership lives in `editions/<id>/plan.yaml` alone; default intake
  edition is `[intake] edition` in `magazine.toml`. `sources.md` is generated;
  do not hand-edit.
- `plan.yaml` supports optional `edition.notes` (issue-wide editorial guidance)
  and per-article `angle` / `notes`, injected as `<editorial_notes>` into writer
  calls when present.
- Content modes (`mag/src/model/kinds.rs`):
  - `article` (`prompts/article.md`): standard single-source feature.
  - `guide` (`prompts/guide.md`): multi-source teaching/synthesis piece.
  - `map` (`prompts/map.md`): issue-level overview written after all other
    articles in the run, receiving them in `<issue_articles>` plus optional
    `source_ids` (may be empty).
  - `explainer` (`prompts/explainer.md`) and `in_a_nutshell`
    (`prompts/in-a-nutshell.md`): legacy multi-source/summary modes; prefer
    `guide` for new synthesis pieces.
  - `verbatim`: source text unchanged (head/tail cleanup only), 10-page cap
    instead of 7.
  - `model_card`: AI model launch post (article + gated `card.json` per model,
    card art via `mag art NNN --only card`, standalone PNGs in
    `editions/NNN/cards/`). Auto-detected on `mag capture` unless `--mode` is set.
  - `brief` (`prompts/brief.md`): one-page news item capped at 400 words (no
    author note, figures, or art; placed after features). Auto-detected on
    `mag capture` unless `--mode` is set.
  See `docs/EDITORIAL_POLICY.md`.
- Page and editorial rules:
  - Features fit in at most 7 A5 reader pages (10 for `verbatim`, 2 for `brief`).
    Editions have no opening editorial.
  - `extracts` rows pull verbatim `code` or `quote` blocks directly from
    captured sources at load time (never rewritten or localized).
  - Fenced code blocks in `article`, `model_card`, `in_a_nutshell`, and `brief`
    must be contiguous exact runs from a captured source (drop whole if not).
    Synthetic modes (`guide`, `map`, `explainer`) may include tiny illustrative
    code blocks.
  - No CommonMark footnote syntax (`[^1]`) in manuscripts.
  - English is the source edition. Spanish (`mag translate`) uses educated
    castellano with restrained Argentine preferences, no slang, and preserves
    Markdown structure, links, and code blocks byte-for-byte.

## Art and typesetting

- Generation and selection are separate; rendering never generates images and
  refuses unpromoted `art/rounds/` paths. `art/rounds/` stays local (gitignored);
  `mag art NNN --promote` converts picks to `art/picks/<stem>.jpg` and repoints
  `edition.yaml`.
- Art gates: each round badges OFF-MODEL (cast-check) and OFF-STYLE
  (`direction.style_check` in the art direction, `prompts/style-check.md`, two
  haiku judges against the model sheet; a fail answer from both flags) and
  BROKEN (integrity: untraced hands, a character drawn twice, impossible scenes
  such as misplaced wheels or a body through a table; two opus judges, either
  rejects, minor defects pass); promote refuses broken or off-style picks.
  `mag art-check <images>... [--integrity]` runs the same judges on any files;
  `mag cast-check NNN [--round <stamp>|all]` re-checks a round and rebuilds the
  showcase.
- Filler art never repeats within an edition (two variants of one brief count as
  a repeat). Cover art carries no baked-in masthead or cover lines; layout owns
  all typography.
- Endpaper (`cover.endpaper_path`, `prompts/endpaper.md`) prints on side 2 of
  `booklet-a4-cover.pdf` only (duplex, short edge).
- Typesetting (`format.typesetting` in `edition.yaml`): `book` (EB Garamond,
  `template-book.typ`, 018+ and default for new issues) or `classic` (frozen
  `template.typ` for 001-017; leave classic alone).
- Brand SVGs are defined in `mag/assets/brand/README.md` (`tools/logo.py`).
- Layout feedback comes from Typst measurement, never character-count guesses.

## Repository rules

- Mechanical beats linguistic: prefer deterministic, measured checks (pixel
  stats, OCR geometry, Typst measurement, string checks) before calling an LLM,
  and gate every LLM output with a mechanical check.
- Keep code concise with low cyclomatic complexity. Style is enforced by
  tooling, not prose: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`
  (named pedantic lints in `mag/Cargo.toml` are `deny`; fix findings instead of
  adding `allow`), `ruff format` / `ruff check` on `tools/`, and
  `mag/tests/nocomments.rs` + `mag/tests/noemdash.rs` (zero comments in
  `mag/src/` and `tools/`, clap help and `__doc__` excepted; never author
  Unicode U+2014 in code, prompts, or prose outside verbatim quotes).
- Setup: `devenv.nix` defines the toolchain and sets `core.hooksPath .githooks`.
  The pre-commit hook runs `cargo fmt --check`, `cargo clippy --all-targets --
  -D warnings`, `ruff format/check` on `tools/`, and `nocomments` + `noemdash`.
  Zero warnings is the standing state.
- Verification: `cargo test` in `mag/`. Tests assert invariants directly; the
  only snapshot is `mag/tests/pdf_fixtures/verdicts.tsv` (re-bless with
  `MAG_PDF_FIXTURES_BLESS=1 cargo test --test pdf_fixtures`).
- Keep `.magazine/`, `output/`, scratch runs, and credentials out of Git.
- NEVER switch to a feature branch; always work on `main` unless a human asks
  otherwise. Commit coherent checkpoints and push when done.
- Assume other agents may be working in this same local repo; do not interfere
  with their uncommitted changes.
