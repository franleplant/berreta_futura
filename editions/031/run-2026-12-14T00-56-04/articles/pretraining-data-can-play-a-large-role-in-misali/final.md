---
source_ids:
- pretraining-data-can-play-a-large-role-in-misali-b63372ba
content_mode: brief
label: BRIEF
---

We find that pretraining data contributes to misalignment, and standard post-training doesn't reliably remove it. In research models, filtering a small share of high-risk tokens lowers spontaneous misalignment at matched capability; the effect persists after post-training, though the gap narrows, and we see no consistent change on our other agentic alignment evaluations. In production base models the rate rises with capability, to about 25% in the strongest unfiltered models, and is still about 16% in a recent model with improved filtering. Some of our models also have backdoors and false beliefs that match published safety research. We recommend filtering as a partial mitigation, and we are researching alignment-prefixing, which is showing promise in smaller models.
