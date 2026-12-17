# Berreta Futura

[Berreta Futura](https://berreta.franleplant.com/) is a magazine about software and AI.
[Read the archive](https://berreta.franleplant.com/archive/), explore the
[reading guides](https://berreta.franleplant.com/guides/), or compare
[AI model API pricing](https://berreta.franleplant.com/model-pricing/).

For programmatic reading, start at [llms.txt](https://berreta.franleplant.com/llms.txt).
The [catalog](https://berreta.franleplant.com/catalog.json) lists HTML and
Markdown URLs for every story. [Guide answers](https://berreta.franleplant.com/guides/answers.json)
link to the exact passage and its supporting stories. [Model data](https://berreta.franleplant.com/cards/models.json)
includes release prices in USD per million tokens. A missing rate is `null`.

The Rust CLI in `mag/` captures articles, edits them and produces a printable A5
magazine, ebooks and the public website.

## Setup

With [Nix](https://install.determinate.systems/nix) and [devenv](https://devenv.sh):

```sh
devenv shell
cargo build --release --manifest-path mag/Cargo.toml
```

With `direnv` installed, run `direnv allow` once to enter the environment
automatically on `cd`. Entering the shell configures `core.hooksPath` to
`.githooks` and puts `mag` on `PATH` from the repository root. The pre-commit
hook runs `cargo fmt`, `cargo clippy -D warnings`, `ruff` on `tools/`, and the
no-comments check.

## Pipeline

Every step prints the next command when it finishes.

```sh
mag capture <url> [--edition NNN]          # source into library/, row into plan.yaml
mag produce editions/NNN/plan.yaml         # writes the run, scaffolds edition.yaml
# edit editions/NNN/edition.yaml
mag art NNN                                # art candidates; pick in art/showcase.html
mag source-codes NNN                       # QR codes for the openers
mag render NNN                             # reader.pdf, booklets, package
mag translate <run dir>                    # Spanish edition
mag site [--out site] [--check]            # static site of the [site] editions
```

`mag render` typesets through Typst in Rust (`mag/src/typeset/`).

`mag print <url>` is a standalone side tool that turns one blog post into a
printable PDF; it is not an edition step.

## Layout

- `library/sources/<id>/`: captured sources (`record.yaml`, verbatim
  `article.md`, `media/`).
- `editions/NNN/`: `plan.yaml`, `edition.yaml`, runs, art, source codes.
  Render output (`render-*`) is not tracked.
- `prompts/`: writer and translator prompts.
- `mag/`: the CLI; `mag/assets/typeset/` holds the Typst template.
- `docs/`: editorial policy, architecture, renderer migration record.

## Verification

```sh
cd mag && cargo test
```

Contributor rules live in `CLAUDE.md`.
