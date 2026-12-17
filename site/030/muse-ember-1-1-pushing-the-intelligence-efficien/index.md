# Muse Ember 1.1: Pushing the Intelligence-Efficiency Frontier

Berreta Futura · 2026-12-14 · MODEL CARD · Meta AI Research

[Article](https://berreta.franleplant.com/030/muse-ember-1-1-pushing-the-intelligence-efficien/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

- [Results](https://berreta.franleplant.com/030/muse-ember-1-1-pushing-the-intelligence-efficien/#section-results)
- [Efficiency](https://berreta.franleplant.com/030/muse-ember-1-1-pushing-the-intelligence-efficien/#section-efficiency)
- [Safety](https://berreta.franleplant.com/030/muse-ember-1-1-pushing-the-intelligence-efficien/#section-safety)
- [Availability](https://berreta.franleplant.com/030/muse-ember-1-1-pushing-the-intelligence-efficien/#section-availability)

Muse Ember 1.1 is smarter than Muse Ember 1.0 across agents, coding and multimodal work, at about half the cost per task. At max reasoning it scores 40.8 on the Artificial Analysis Intelligence Index for $0.077 per task; Muse Ember 1.0 scored 36.1 for $0.136. It's free through December 15, then $0.07 per million input tokens and $0.35 per million output, 30% below Muse Ember 1.0.

## Results

Muse Ember 1.1 carries more business workflows through to the end, handles the coding subtasks agents send off hundreds of times a session, and reads long documents and fine visual detail more accurately than before. It isn't ahead everywhere: on FrontierCode, Claude Haiku 5.5 scores higher.

| Benchmark | Muse Ember 1.1 | Muse Ember 1.0 | Claude Haiku 5.5 | GPT-6 Luna |
|---|---|---|---|---|
| AutomationBench-AA | 42.2 | 37.8 | 13.9 | 20.2 |
| Terminal-Bench 4.1-AA | 54.0 | 41.9 | 33.3 | 12.6 |
| FrontierCode 2.0.1-AA | 29.7 | 27.0 | 34.9 | 25.2 |
| OSWorld 2.1 (binary) | 39.1 | 33.8 | 27.8 | 17.0 |
| Artificial Analysis Index | 41 | 36 | 37 | 28 |

All models at max reasoning effort. Artificial Analysis results as published December 8, 2026; other results from our internal evaluation suite.

It works especially well as a subagent: a larger model like Muse Wonder plans, Muse Ember handles the volume.

## Efficiency

Muse Ember 1.1 has a more efficient architecture. Longer contexts now add much less to our cost per new token: with 256K tokens of context, it costs about as much per generated token as Muse Ember 1.0 did with 48K. These figures are estimated from measured serving throughput per GPU.

We're passing those savings on. Cached input reads cost 50% less, new input and output tokens 30% less, and the long-context premium is gone.

## Safety

We evaluated Muse Ember 1.1 under our Meta Superintelligence Scaling Framework, the same one we apply to our larger models. After mitigation, it was below the framework's high-risk thresholds for chemical and biological, cybersecurity and loss-of-control risks. It received the same core safety training and runs with the same system guardrails on Meta Model API.

## Availability

- Available today on Muse Code and the Meta Model API as `muse-ember-1.1`.
- Free through December 15. After that: $0.07 per million input tokens, $0.35 per million output, $0.002 per million cached input, the same price at every prompt length.
- 1M-token context window, up to 512K output tokens.
- Also on Google Cloud, Cloudflare, Oracle, OpenCode, OpenRouter, Vercel and Box.

Figure · [Intelligence vs.](https://berreta.franleplant.com/030/muse-ember-1-1-pushing-the-intelligence-efficien/#figure-figure-1)

Figure · [Cost Per Token as Context Grows](https://berreta.franleplant.com/030/muse-ember-1-1-pushing-the-intelligence-efficien/#figure-figure-2)

## Original sources

- [Muse Ember 1.1: Pushing the Intelligence-Efficiency Frontier](https://research.meta.ai/blog/muse-ember-1-1) · 2026-12-08
