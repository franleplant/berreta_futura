# Introducing TanStack Oracles

Berreta Futura · 2026-12-06 · ARTICLE · Kyle Mathews

[Article](https://berreta.franleplant.com/028/introducing-tanstack-oracles/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [Laws, models, and histories](https://berreta.franleplant.com/028/introducing-tanstack-oracles/#section-laws-models-and-histories)
- [When the oracle is wrong](https://berreta.franleplant.com/028/introducing-tanstack-oracles/#section-when-the-oracle-is-wrong)
- [Testing the oracle](https://berreta.franleplant.com/028/introducing-tanstack-oracles/#section-testing-the-oracle)
- [What it changes](https://berreta.franleplant.com/028/introducing-tanstack-oracles/#section-what-it-changes)

I'm sharing an early preview of TanStack Oracles, a framework that helps developers define how software should behave and test real implementations against those requirements. Coding agents can now produce far more code than we can comfortably review, so verification is becoming the bottleneck. Oracles combines property-based testing, model-based testing, fuzzing, and mutation testing into one framework that agents can use to find and enforce behavioral requirements. I've tested it on more than 100 repositories, including many of the most-downloaded packages on npm, and it found bugs in every one.

## Laws, models, and histories

A **law** is a statement of expected behavior, independent of how the code works. In Headroom, my scrolling-header library, the law was that the wrapper must track the header's height. Oracles generated sequences of changes to the header and checked the layout after each one. One sequence exposed a bug in an earlier version: when the header grew, the wrapper still reserved the old height, and the header covered the content below.

Some answers can't be measured directly. Take a TanStack DB query showing the ten highest-priority open tasks, ties broken by ID. Production maintains it incrementally. A small **model** keeps tasks in a plain `Map` and recomputes everything after each batch: filter, sort, take ten. Oracles runs the same **history** against production through a **driver**, and a **check** compares the results after each batch.

One history, two answers.

The model must be independent. If it reused production's code, it might reproduce the same bug, and the framework can't guarantee that independence; the agent and I have to review it. Neither answer is automatically right. Both must honor the law, and if the law doesn't settle a disagreement, the agent asks me to decide. Failing histories **shrink**: in my illustrative example, a long sequence reduces to adding C and then completing C. Expected `[]`, actual `[C]`.

## When the oracle is wrong

A reviewing agent found that my TanStack DB test subscriber used `Map.set` for both inserts and updates, so an update to a missing row silently created it. Production was sending exactly such updates after certain optimistic deletes. I strengthened the checker, and without a single new history, 26 of the existing 378 cases started failing. Fixing production made them pass.

Now, when a bug gets through, I ask two questions: why did production get it wrong, and why didn't the oracle catch it? The second is often much more interesting.

## Testing the oracle

I check two things about a passing oracle. Did it reach the situations where bugs hide? **Constructed histories** target them, such as two tasks competing for the tenth slot. Would the checker notice a wrong answer? A **calibration** feeds it a deliberate corruption, `[B, A]` instead of `[A, B]`, and requires the ordering law to reject it.

The `oracle-gaps` CLI challenges the whole oracle. It mutates copies of the production code an oracle owns and reports changes no law rejects. I don't allow these gaps to be waived; agents are remarkably good at finding reasons to excuse a failing check. The ideal oracle is a system that actively searches for reasons not to trust itself.

## What it changes

Captured decisions become executable. If an agent optimizing the task query changes how ties are ordered, the oracle fails, names the law, and points back to why the decision was made. It's a form of memory that becomes relevant when the code runs afoul of it, and each bug the oracle missed can strengthen it for the next agent. As more judgment becomes enforceable, the implementation itself starts to become replaceable.

I'd love to explore Oracles growing into an agent-powered optimizing compiler, modular in the way LLVM is. I think working all of this out will be a multi-year effort across the industry. In 2027, I'll be working with the Protocol Institute on a Future of Programming research effort. My employer, Databricks, is sponsoring my time on this work and the research group directly.

Figure · [An oracle test on the query for the ten highest-priority open tasks. After adding A, B and C and completing C, TanStack DB returns \[C, A, B\] while the independent model expects \[A, B\]; shrinking reduces the failing history to adding C and completing C.](https://berreta.franleplant.com/028/introducing-tanstack-oracles/#figure-figure-1)

## Original sources

- [Introducing TanStack Oracles](https://tanstack.com/blog/introducing-tanstack-oracles) · 2026-12-03
