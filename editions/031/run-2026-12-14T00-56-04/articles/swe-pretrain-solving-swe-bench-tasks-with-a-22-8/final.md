---
source_ids:
- swe-pretrain-solving-swe-bench-tasks-with-a-22-8-d188f174
content_mode: brief
label: BRIEF
---

A 22.8M non-embedding model, trained from scratch on coding agent traces at 32K context with no general pre-training and no teacher, solves 3 of 91 tasks on subset91, an easier subset of SWE-bench Verified; a 905M model trained the same way solves 34. We call this agentic pre-training: train only on agent traces, and select architectures and algorithms with an agentic metric, Dev AgenticBPB, which scores the bytes of tool-call arguments. A swarm of 72 coding agents built the recipe, and we kept only the changes that lowered Dev AgenticBPB when re-tested alone. The metric has blind spots. It misses the closing token and overshoots at 905M. We release the swarm's forum in full, covering every branch, issue, comment, and scored job record.
