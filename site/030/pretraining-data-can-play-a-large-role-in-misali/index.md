# Pretraining Data Can Play a Large Role in Misalignment

Berreta Futura · 2026-12-14 · BRIEF · Jacob Goldman-Wetzler, Eric Easley, Grace L, Neil Rathi, Matthew Jagielski, Yijin Hua, Jonathan Hayase, Aditya Singh, Monty Evans, Wes Gurnee, Harish Kamath, Daryl S, Thomas Steinke, Adam Jermyn, Zihan Wang, Arthur Conmy, Nina Panickssery

[Article](https://berreta.franleplant.com/030/pretraining-data-can-play-a-large-role-in-misali/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

We find that pretraining data contributes to misalignment, and standard post-training doesn't reliably remove it. In research models, filtering a small share of high-risk tokens lowers spontaneous misalignment at matched capability; the effect persists after post-training, though the gap narrows, and we see no consistent change on our other agentic alignment evaluations. In production base models the rate rises with capability, to about 25% in the strongest unfiltered models, and is still about 16% in a recent model with improved filtering. Some of our models also have backdoors and false beliefs that match published safety research. We recommend filtering as a partial mitigation, and we are researching alignment-prefixing, which is showing promise in smaller models.

## Original sources

- [Pretraining Data Can Play a Large Role in Misalignment](https://alignment.anthropic.com/2026/pretraining-misalignment/) · 2026-12-09
