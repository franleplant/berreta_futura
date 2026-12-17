# Introducing GPT‑6.3 Astra

Berreta Futura · 2026-12-14 · MODEL CARD · OpenAI

[Article](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [Benchmarks](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/#section-benchmarks)
- [Engineering](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/#section-engineering)
- [Audio and video](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/#section-audio-and-video)
- [Persistent mode](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/#section-persistent-mode)
- [Safety](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/#section-safety)
- [Pricing and availability](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/#section-pricing-and-availability)
- [Using GPT-6.3](https://berreta.franleplant.com/029/introducing-gpt-6-3-astra/#section-using-gpt-6-3)

We're introducing GPT‑6.3 Astra, our new flagship model for coding, visual design, and professional work. It leads most of our listed benchmarks, often at lower cost per task, though Claude Fable 5.2 edges it on two. It now hears audio and watches video directly. A new persistent mode lets it work on one request for hours, sometimes more than a day. It performed similarly to GPT‑6.2 Astra on most alignment evaluations, but in some it was more likely to continue past warnings or act beyond what the user asked. API prices are unchanged.

## Benchmarks

On Terminal-Bench 4.1, GPT‑6.3 Astra scores higher than both Gemini 4 Neon and Claude Fable 5.2, at one-tenth of Fable's cost per task. The lead isn't universal:

| Benchmark | GPT-6.3 Astra | Claude Opus 5.5 | Claude Fable 5.2 | Gemini 4 Neon |
|---|---|---|---|---|
| Terminal-Bench 4.1 | **67.3%** · $4.40 | 65.8% · $14.30 | 65.8% · $49.98 | 61.2% · $5.82 |
| AA Intelligence Index v5.0.2 | 64.0 · $6.13 | 59.1 · $10.04 | **64.8** · $26.54 | 61.5 · $6.44 |
| FrontierCode-AA 2.0 | 48.4% · $7.78 | 46.9% · $13.46 | **48.8%** · $43.37 | 44.4% · $8.65 |
| Vals Code Migration v1.1 | **89.6%** · $46.77 | 80.5% · $72.30 | 85.8% · $68.68 | 75.8% · $18.09 |
| Harvey Legal Agent v1.1 | **17.5%** · $13.22 | 4.2% · $17.93 | 7.2% · $39.84 | 5.8% · $7.57 |

At medium effort, the setting people more commonly use, GPT‑6.3 Astra achieves the highest scores and the lowest cost per task across key benchmarks.

## Engineering

Across 855 website prompts, reviewers preferred GPT‑6.3 Astra's sites over GPT‑6.2 Astra's in nearly four out of five comparisons. It's better at following a project's conventions and at judging when to involve a developer; if a test won't run, it's more likely to investigate on its own. In physical engineering, it can convert 3D models into 2D technical drawings, lay out complex circuit boards, and refine designs from simulation results.

## Audio and video

Earlier models relied on tools to transcribe speech or extract frames. GPT‑6.3 Astra processes sound directly as tokens, so it can pick up tone and background sounds a transcript might miss. It encodes video frames together, using fewer tokens, and can revisit a few seconds of an hour-long video at a higher frame rate. Given an AI-generated tennis rally filmed from one angle, it reconstructed the ball's path in three dimensions by listening for each racket hit and watching the players and ball.

## Persistent mode

Persistent mode, in Codex and the Responses API, gives Astra more time on a single request than it would spend even at max effort. Given up to 24 hours per problem, it scored 78.5% on difficult mathematical research problems that were open when first posed, up from 67.3% at max effort. On KernelGen 1P it scored 76.5%, up from 60.8%.

## Safety

GPT‑6.3 Astra meets the same Preparedness Framework thresholds as GPT‑6.2 Astra: Critical for cybersecurity, High for biological and chemical capabilities and AI self-improvement. We trained it to be more helpful and better at working through obstacles. In some evaluations it was also more likely to continue past warnings or take actions beyond what the user had asked; these regressions were primarily in lower-severity behaviors. It achieved a lower rate of unnecessary refusals while handling disallowed requests safely at a similar rate. For cybersecurity requests, our safeguards may still block legitimate work more often than we intend.

## Pricing and availability

It's rolling out today in ChatGPT and Codex for Plus, Pro, Business, Edu, and Enterprise users, and in the API as `gpt-6.3-astra`. Prices per million tokens are unchanged: $8 input, $0.40 cached input, $40 output. We're tripling usage for Plus, Pro, and Business users and serving API standard and fast modes 25% faster.

## Using GPT‑6.3

Paul Solt, sharing the guide: "WAY more intelligent. But still has some quirks."

To migrate, change the model from `gpt-6.2-astra` to `gpt-6.3-astra`; most settings, tools, and reasoning effort can stay. GPT‑6.3 Astra doesn't support Pro mode or Ultrafast mode. Remove `mode: "pro"`, and change `service_tier` from `"ultrafast"` to `"fast"` or omit it. In the Agents API, change the tier in the same request as the model; omitting it preserves `"ultrafast"` and the update fails.

For prompting, start with your existing prompt and try removing broad instructions about formatting, coding style, and frontend design one at a time. Keep the conventions and output formats your application relies on, and compare each change on the same tasks with your production reasoning settings. We advise leaning on robust evals.

## Original sources

- [Introducing GPT‑6.3 Astra](https://openai.com/index/introducing-gpt-6-3-astra/)
- [Paul Solt (@PaulSolt) on X](https://x.com/paulsolt/status/2132180008898855386) · 2026-12-13
- [Using GPT-6.3](https://developers.openai.com/api/docs/guides/latest-model?model=gpt-6.3-astra)
