# prompts/

The writer prompts are **verbatim by design**. They came out of side-by-side
experiments (2026-08-06): short style-mix prompts against a strong model beat
the old prompt-pack + five-lens judge loop on writing quality, at a fraction
of the cost. Do not add instructions, style docs, format contracts, or
examples to them: if a prompt needs to change, change it from new
side-by-side evidence, not by accretion.

## Writer prompts (used by `mag produce`)

| file | content_mode | notes |
|---|---|---|
| `article.md` | `faithful_synthesis`, `faithful_edit` | general articles |
| `in-a-nutshell.md` | `in_a_nutshell` | `{topic}` is replaced with the article title from the plan row |
| `explainer.md` | `explainer` | multi-source teaching piece: user, developer, then internals; `{topic}` as above |
| `guide.md` | `guide` | multi-source teaching piece on a topic or technique; `{topic}` as above |
| `map.md` | `map` | issue-level map written after the other articles, receiving `<issue_articles>` and optional `<sources>` |
| `brief.md` | `brief` | one-page news brief capped at 400 words |

How a writer call is assembled (this is the *whole* prompt; `<issue_articles>` is included for `map`, and `<editorial_notes>` when `edition.notes` or article `angle`/`notes` is set in `plan.yaml`):

```
<sources>

{source extraction(s), pasted}

</sources>

{prompt file, verbatim}
```

The writer's reply is the manuscript body, taken as-is. Frontmatter never
comes from the writer: article frontmatter (`source_ids`, `content_mode`,
`label`) is assembled deterministically from the plan row, and the
editorial's `title` is extracted from the finished manuscript by the cheap
`--frontmatter-model` (default `haiku`).

Default writer model: `opus` (`--writer-model`, `<backend>:<model>[@effort]`
specs per `mag/src/caller.rs`).

## Other prompts

- `translation-es.md` - `mag translate`
- `cover-art-candidates.md` - `mag art`
- `model-card.md` - the `model_card` card call in `mag produce` (gated in `mag/src/modelcard.rs`)
- `model-card-detect.md` - the launch-post check in `mag capture`
- `model-card-sources.md` - the web search for a card's missing facts in `mag produce`
