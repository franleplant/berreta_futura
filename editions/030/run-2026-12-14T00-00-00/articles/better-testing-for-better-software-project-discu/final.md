---
source_ids:
- better-testing-for-better-software-project-discu-1b4cc961
content_mode: article
label: ARTICLE
---

Despite billions of lines of test code, many new bugs are found every day. Watching 30+ Canonical engineering teams learn to build with agents, I believe, perhaps counter-intuitively to some, that we will build better software with agents than we ever have before. Agents can dramatically lower the barrier to property-based testing, deterministic simulation, model-based testing and proofs, but that doesn't mean it's going to be easy. Three engineers on our Dqlite team recently shared two machine-checked safety proofs for Raft, over 10,000 lines, most of the writing delegated to agents, though reviewed by a small team and with some refinement proofs still written by hand. Along the way they found that an existing etcd Raft invariant was false. If we spend less time typing code, I'd like us to spend more of it thinking about what correctness means for our software.

## Traditional testing

Most developers, myself included, live among unit, integration and E2E tests. Unit tests are fast and isolated, but often rely on dependency injection or mocking, and it's there they become imprecise or difficult to reason about. Integration and E2E tests trade mocks for simpler versions of real services, such as an actual PostgreSQL container. As suites grow, they become hard to maintain, and often slow and expensive to run.

Suppose a test writes a value, restarts the database and checks the value is still there. How many places could the crash happen, and in what state? How many of those combinations am I likely to enumerate accurately?

## Properties, simulations, models and proofs

I'd struggle to enumerate every sequence, but I can state what I expect: an acknowledged write should persist after a restart. Given such a property, a test runner can try many sequences to find one that fails it. A speaker at BugBash EU framed modern testing as "Properties, Simulations and Proofs"; I'd add "Model-based Tests" between simulations and proofs. Making model tests and proofs part of daily work is an incredibly high bar, and proofs often apply only to the most critical code, but the teams who get there are often those writing the highest quality software.

### Property-based testing

You describe what should always be true and check it against many generated inputs. First you ask about the shape of inputs and outputs: bounds, ordering, maximum lengths. A property then reduces to a plain statement, such as "adding an element to a set should not result in duplicates", and seeded generators produce the cases. Fuzzing is similar, though its goals differ: fuzzers usually run long and target specific paths, and one can search for an input that falsifies a property.

PBT forces a better mental model and exposes implicit assumptions. The costs are slower tests and generators that are hard to write well. I've been impressed with Hegel, which has bindings for most popular languages and agent skills; colleagues have enjoyed Hypothesis, from the same authors.

### Deterministic simulation testing

Will Wilson demonstrated it publicly for FoundationDB at Strange Loop in 2014. Every source of non-determinism, including clock, randomness and I/O, is externalised or pluggable, often inside a single-threaded event loop. Because the simulator controls time, it can compress days or weeks into hours or minutes while injecting faults, and the same seed reproduces a failure.

This is very hard to retrofit. FoundationDB was built this way from day one; TigerBeetle, Dropbox and FrostDB followed. FrostDB retrofitted DST to its Go implementation and found data loss and duplication bugs before its Rust rewrite. For software not built for it, Antithesis offers more generic simulation testing. Canonical is partnering with Antithesis to test next-generation Dqlite and snapd.

### Model-based testing

MBT uses abstract models of expected behaviour, as state machines and transitions, to generate tests that cover as many (or all) transitions as possible. It has the steepest learning curve so far: models demand deep upfront thought, can feel mathematical, and must be maintained alongside the code. In return, in Hypothesis or fast-check the model acts as a test oracle. Random commands hit both system and model, their states are compared at every step, and any failing sequence shrinks to a shorter reproducer.

It suits protocols, databases and distributed systems, and is more powerful with DST: PBT generates inputs, MBT verifies state transitions, DST injects faults deterministically.

### Proofs

A proof establishes a stated property for every case admitted by its assumptions. Tools include proof assistants (Lean, Rocq, Isabelle), specification and refinement (TLA+), and high-assurance languages such as SPARK. Proofs can take longer than the code: seL4's functional correctness proof reportedly took roughly 11 person-years, plus 9 for frameworks and tools, against 2 for the kernel.

Complete formal proof of a Linux distribution is, in my opinion, a work of fiction, but proving high-leverage components such as cryptography libraries or parts of the boot process could be beneficial. Lean maps relatively well to safe, sequential Rust.

## What agents change

Agents can't do your thinking for you. You must still reason about how your software should behave. What's changed is that agents can help write property generators, adapt code for simulation testing, instrument code and generate models, and have proven particularly effective with theorem provers like Lean. I think they can bridge the knowledge and ergonomic gap that has kept many engineers from formal testing.

With the University of Bristol, we'll explore whether we can instrument an existing C program enough to model its observed behaviour, then use that model to test a prospective Rust translation. Differences would be grounds for investigation; some, such as removing undefined or unsafe behaviour, could be beneficial. Deciding which behaviour to preserve is an engineering and product decision, and exactly the sort I think humans should spend their time on.
