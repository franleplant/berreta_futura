# How we continuously validate formal specifications in production

Berreta Futura · 2026-11-30 · ARTICLE · Nicolas Couvrat

[Article](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [How specifications drift](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#section-how-specifications-drift)
- [Why invariants weren’t enough](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#section-why-invariants-weren-t-enough)
- [Refinement](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#section-refinement)
- [From specification to monitor](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#section-from-specification-to-monitor)
- [Validating Husky](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#section-validating-husky)
- [What we found](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#section-what-we-found)
- [Limits and next steps](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#section-limits-and-next-steps)

At Datadog, we had a formally verified TLA+ model of the routing system in Husky, our event database. It matched production when we wrote it. Then Husky evolved, and a change to its placement logic let conflicting placements persist in production for about a year. They were harmless during normal operation, but just two of them would have crashed Husky’s backfill system while it recovered from placement data loss. We didn’t find this by triggering that failure. We found it by checking production behavior against our specifications with FETCh (Formal Execution Trace Checker), a system we built that turns TLA+ specifications into runtime monitors.

## How specifications drift

A specification has to be tractable, so it has to be an abstraction. Expert review judges whether the abstraction is sound, but a review is a point-in-time evaluation, and production systems keep changing. Because the specification itself still appears correct, the drift can create a false sense of confidence.

## Why invariants weren’t enough

What makes a specification model-checkable conflicts with what makes it observable. A model checker needs bounded inputs and a description of how things happen. A running system needs a specification that accepts unbounded inputs and states only what is allowed. This tension helps explain why existing approaches, such as PObserve, often monitor invariants rather than the specification.

Invariants aren’t enough. Take a lock server whose specification allows a release only when the lock is held. A naive implementation asserts on acquire, so the invariant “no lock is held twice” holds. It can still release the same lock twice, a transition the specification forbids. We didn’t just want to know whether a few properties held. We wanted to know whether the system still behaved according to the specification.

## Refinement

We chose TLA+ mainly for refinement: specification B refines A if every behavior B allows is also allowed by A. We write an observable specification A and a model-checkable B that refines it by adding bounds. The model checker verifies B against A; FETCh validates A against production. One formal foundation is then observable, model-checkable, and provable with theorem provers such as Isabelle or Zenon.

## From specification to monitor

FETCh maps a specification’s variables to monitor state and each action in `Next` to a Rust function. For each event, the monitor checks preconditions and applies the update. A failed precondition means the implementation and specification have diverged.

TLA+ is untyped, so FETCh builds a lightweight type system from three things: a `\E x \in S` prefix on each action, annotations such as `\* fetch:u32`, and the usual `TypeOK` conjunct. Generated code uses `FetchMap` and `FetchSet` instead of `HashMap`, so the storage underneath can be swapped at production scale.

## Validating Husky

We wanted to confirm that two events with the same ID always go to the same shard. Duplicates can increase customer billing, corrupt query results, and cause false positives or negatives in monitor evaluations.

Our first specification modeled routing as one function from event IDs to shards. The monitor would have had to track trillions of distinct event IDs over an ingestion window. We ruled out Bloom filters: we expected routing errors to be rare, so we needed exact results.

So we split the work:

- `Router.tla` runs per process in a sidecar and checks that events are published with previously received, unmodified placements and the correct hash function. Events are spread across thousands of instances, the state needn’t survive restarts, and we don’t send a validation payload per event over the network. New annotations, `fetch:proc_type` and `fetch:per_proc`, make the monitor process-local.
- `PlacementStorage.tla` checks globally that placements don’t overlap. There are only a few million, still too many for memory, so we backed `FetchMap` and `FetchSet` with RocksDB.

We refactored our existing specifications to refine both, and wrote a formal proof that consistent routing cannot be broken if both are respected.

## What we found

In the sidecar, p90 overhead was about 2% CPU and under 0.2% memory, across thousands of pods processing tens of millions of events per second. Batch validation of several days of data, several million placements, took around an hour on 1 CPU and a few gigabytes of memory.

The routing service conformed to `Router.tla`; we detected no violations. The `PlacementStorage.tla` monitor did trigger. A year earlier, we had added special cases that skipped deduplication and allowed conflicting placements to improve balancing. We missed that those placements were still being persisted. We estimate fewer than 0.01% conflict, but two are enough to crash backfill, which does not tolerate conflicts. The failure needs placement data loss, a rare scenario we can’t realistically exercise through conventional test suites. After we stopped persisting the conflicting placements, FETCh detected no further violations in the monitored traffic.

## Limits and next steps

The transpiler supports only a subset of TLA+ and checks preconditions only against the current state. Instrumenting a distributed system takes engineering effort. Validating global state at production scale remains challenging and often needs system-specific solutions.

We expect this alignment to become more important as more code is generated by AI systems, since formal specifications can give a machine-checkable definition of correctness. We’re improving FETCh, integrating it more deeply into CI/CD, and exploring other systems that could benefit from runtime validation.

Figure · [Two histograms with CPU and memory overhead introduced by the FETCh sidecar across routing service pods.](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/#figure-figure-1)

## Original sources

- [How we continuously validate formal specifications in production](https://www.datadoghq.com/blog/engineering/continuous-formal-spec-validation/) · 2026-11-05
