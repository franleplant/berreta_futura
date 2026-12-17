# Model checking with TLA+ and Rust

What a model checker can establish, how to choose between TLA+ and Stateright, and how to keep a specification aligned with production.

[Reading guide](https://berreta.franleplant.com/guides/model-checking/)

## [What does a successful model check establish?](https://berreta.franleplant.com/guides/model-checking/#bounds)

A model checker explores the states reachable under the rules and bounds you give it. For a lock service, you might ask whether two clients can both believe they own the lock. A counterexample gives you a sequence of steps to inspect. A successful exhaustive run establishes the property within the model and bounds you checked.

- [Model checking with TLA+](https://berreta.franleplant.com/025/model-checking-with-tla/) · [Markdown](https://berreta.franleplant.com/025/model-checking-with-tla/index.md)
- [Verifying formal models of Raft implementations](https://berreta.franleplant.com/023/verifying-formal-models-of-raft-implementations/) · [Markdown](https://berreta.franleplant.com/023/verifying-formal-models-of-raft-implementations/index.md)

## [Should you start with TLA+ or Stateright?](https://berreta.franleplant.com/guides/model-checking/#languages)

Use TLA+ to describe state transitions independently of a particular implementation. Stateright lets you express actors and messages in Rust, which can make it easier to share logic with a running system. In either case, start with a small number of actors and a concrete invariant. Then increase the bounds and watch how the number of states grows.

- [Stateright: a model checker that runs your Rust](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/) · [Markdown](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/index.md)
- [Model checking a distributed protocol with Stateright](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/) · [Markdown](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/index.md)

## [How can a verified design drift from production?](https://berreta.franleplant.com/guides/model-checking/#drift)

A change to a running system can invalidate the assumptions of an older model. Datadog describes a placement rule that changed after its routing model had been verified. Checking production events against the specification gave the team a way to catch divergence. Faster state exploration addresses a separate problem, the cost of checking larger models.

- [How we continuously validate formal specifications in production](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/) · [Markdown](https://berreta.franleplant.com/026/how-we-continuously-validate-formal-specificatio/index.md)
- [TLA+ Model Checking 4,600× Faster on a GPU: PaxosCommit in 3.65 Seconds](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/) · [Markdown](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/index.md)
