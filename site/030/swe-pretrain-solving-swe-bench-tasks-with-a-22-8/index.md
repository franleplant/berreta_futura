# SWE-PreTrain: Solving SWE-bench Tasks with a 22.8M Model

Berreta Futura · 2026-12-14 · BRIEF · Wenhao Chai

[Article](https://berreta.franleplant.com/030/swe-pretrain-solving-swe-bench-tasks-with-a-22-8/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

A 22.8M non-embedding model, trained from scratch on coding agent traces at 32K context with no general pre-training and no teacher, solves 3 of 91 tasks on subset91, an easier subset of SWE-bench Verified; a 905M model trained the same way solves 34. We call this agentic pre-training: train only on agent traces, and select architectures and algorithms with an agentic metric, Dev AgenticBPB, which scores the bytes of tool-call arguments. A swarm of 72 coding agents built the recipe, and we kept only the changes that lowered Dev AgenticBPB when re-tested alone. The metric has blind spots. It misses the closing token and overshoots at 905M. We release the swarm's forum in full, covering every branch, issue, comment, and scored job record.

## Original sources

- [SWE-PreTrain: Solving SWE-bench Tasks with a 22.8M Model](https://wenhaochai.com/blogs/swe-pretrain.html) · 2026-12-06
