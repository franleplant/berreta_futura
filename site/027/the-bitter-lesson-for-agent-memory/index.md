# The bitter lesson for agent memory

Berreta Futura · 2026-12-06 · ARTICLE · Arjun Kumar

[Article](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

- [What a memory system does](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#section-what-a-memory-system-does)
- [Setup](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#section-setup)
- [Results](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#section-results)
- [Why it works](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#section-why-it-works)
- [What memory is still for](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#section-what-memory-is-still-for)
- [Conclusion](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#section-conclusion)

Models can't form long-term memories. To carry context across sessions, we build memory systems that compress experience into a store and retrieve from it later. We tested the alternative: no compression at all, just an agent running SQL queries and FTS5 search over its own immutable event log. It beats or matches specialised memory systems in all major memory benchmarks, and it scales with model intelligence. We argue that memory systems lose task-relevant information when they compress, because they must guess future queries. Search defers compression until query time. We propose a memory design built as a hierarchy of derived views over that log.

## What a memory system does

Memory is information from the past that reduces uncertainty in the future. A memory system *encodes* experience, *consolidates* it, and *retrieves* it. Each step can be open-loop, following fixed rules without feedback, or closed-loop, where the agent acts, observes, and adjusts.

| System | Encoding | Consolidation | Retrieval |
|:--|:--|:--|:--|
| Mem0 | Open-loop (per-turn fact extraction) | None | Open-loop (`top_k` vector search) |
| Supermemory | Open-loop (batched extraction) | Open-loop (dreaming) | Open-loop |
| Codex | Open-loop (idle summaries) | Open-loop (index) | Hybrid |
| Letta / Claude | Closed-loop (file tools) | Open-loop (sleep / dreaming) | Closed-loop |
| Raw logs | None | None | Closed-loop (FTS5 + SQL) |

## Setup

Our system has no encoding or consolidation step. For multi-session benchmarks, the agent gets four tools to list, search, read, and query past sessions. For single-session benchmarks, it gets three: `describe`, `search`, and `query` over one event log. For a dreaming arm, modelled after Anthropic's approach, a reflection agent wrote a wiki from the log and task feedback after each task.

We tested on DolphinBench, LongMemEval V1 and V2, BEAM, and Continual Learning Bench. We tuned our BEAM prompts on 20 questions from BEAM-100K, since the grading rubrics are non-obvious from the questions; we found this consistent with how other systems run their benchmarks.

## Results

**Search beats specialised systems.** On DolphinBench with GPT-5.6 Luna, raw logs score 85.7% at $4.73, against Graphon's 84.0% at $11.84 and Mem0's 70.7% at $96.21. Graphon and Supermemory are self-reported. Raw logs also lead LongMemEval V1 (94.6% on S, 92.2% on M) and all four BEAM sizes up to 10M tokens. On LongMemEval V2 we score 79.8%, close behind AgentRunbook-C at 81.2%, which also searches raw transcripts.

**Search scales with intelligence.** On DolphinBench, moving from GPT-6 Luna to GPT-6.1 Terra to GPT-6.1 Sol lifts accuracy from 87.2% to 90.5% to 93.8%, beating bare 500K in-context learning at every tier for roughly a tenth of the cost. The gain grows with history size: +6.4 points on BEAM-100K, +13.8 on BEAM-10M. Stronger models write better SQL, and this translates directly into recall.

**Dreaming adds no gain on strong models.** On Continual Learning Bench, raw logs roughly double the stateless baseline on frontier models: 0.422 to 0.768 on Opus 5.5, 0.282 to 0.727 on GPT-6.1 Terra. Adding a wiki helps smaller and mid-tier models (+0.227 on Sonnet 5.5, +0.134 on Haiku 5.5, +0.118 on GPT-6 Luna), shrinks to +0.039 within run-to-run spread on GPT-6.1 Sol, and disappears on the strongest (−0.004 on Terra, −0.011 on Opus). These are means over five runs, three for Sonnet 5.5 raw logs. Wikis act as a scaffold for weaker models, while stronger models reconstruct what they need from the log.

## Why it works

Compression guesses which questions will come. Search waits for them.

One task asks for the mean deviation of electronics prices after a migration left three price columns: `prc`, `prc_usd`, and `prc_v2`. Sonnet 5.5, with logs and wiki, runs four database queries and answers wrong; its notes never recorded the right column. Opus 5.5 with raw logs searches the log for "electronics price", finds `prc_v2` around events 67–68, reads the post-migration tail, and answers in a single query.

Letta's sleep-time compute paper saw something similar: pre-computed stores helped most when queries were predictable, and test-time compute was preferable when they weren't.

## What memory is still for

Searching the log for every query might not be practical for all tasks, especially where latency matters. The job of a memory store, then, is to maximise the epistemic value of search, and there are two ways to do it.

**Cache.** Frequently needed facts, such as where a user lives, can sit in context with references to the events they came from. A contradicting event invalidates the entry and links to the new one.

**Index.** High information scent, such as FTS5 snippets, table names, and episode summaries, cuts the hops needed to reach a fact and keeps the agent from giving up too early.

Together these form a hierarchy over the log:

- **L0, hot cache:** materialised views, zero hops, sized by access frequency.
- **L1, index:** high-scent pointers into the log, one hop.
- **L2, event log:** lossless source of truth, unlimited capacity.

We don't test this design here. That will be for a future essay.

## Conclusion

Biological memory compresses because raw sensory events are ephemeral and can't be accessed again. Computers don't share that constraint: storage within an agent's lifetime is practically unlimited. If Leonard Shelby in *Memento* had every frame of his life recorded, he might have been better off searching the recordings. Memory systems should focus on reducing the cost of search over an immutable event log.

Figure · [DolphinBench, 600 tasks: tasks passed against total run cost on a log scale. Raw logs pass 85.7% for $4.73, ahead of Graphon V1, Supermemory, Mem0, Hindsight, Honcho and the built-in memory; Graphon V1 and Supermemory figures are self-reported.](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#figure-figure-1)

Figure · [Continual Learning Bench, database exploration: mean reward for a stateless baseline, raw logs, and raw logs plus a wiki across six models. The wiki lifts the smaller models and changes little on Opus 5.5 and GPT-6.1 Terra; means over five runs, whiskers show min to max.](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#figure-figure-2)

Figure · [The proposed hierarchy over an immutable event log: an L0 hot cache of materialised values at zero hops, an L1 index of high-scent pointers at one hop, and the L2 event log as lossless source of truth.](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/#figure-figure-3)

## Original sources

- [The bitter lesson for agent memory](https://hatchery.build/blog/the-bitter-lesson-for-agent-memory) · 2026-12-02
