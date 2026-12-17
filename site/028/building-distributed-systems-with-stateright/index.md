# Stateright: a model checker that runs your Rust

Berreta Futura · 2026-12-06 · GUIDE · Jonathan Nadal, Murat Demirbas

[Article](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [Why distributed systems are hard](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-why-distributed-systems-are-hard)
- [What existing techniques catch](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-what-existing-techniques-catch)
- [The bet Stateright makes](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-the-bet-stateright-makes)
- [Linearizability, built in](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-linearizability-built-in)
- [The Explorer](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-the-explorer)
- [Against TLA+](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-against-tla)
- [What it is bad at](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-what-it-is-bad-at)
- [When to reach for it](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#section-when-to-reach-for-it)

Distributed programs fail in the gaps between machines: a message arrives late, twice, or never; a node crashes halfway through a step. Ordinary tests try one path through those possibilities. A model checker tries all of them, up to a limit you set. Stateright is a model checker written as a Rust library, built by Jonathan Nadal. Its central bet is that you check the same Rust code you ship, so the design you verified cannot quietly drift from the program you run. It adds a web UI for walking through system behaviour step by step, and a built-in test for linearizability. Compared with TLA+, the established tool, it is faster and closer to production code, but more verbose and less expressive.

## Why distributed systems are hard

The root problem is nondeterminism: the same program, given the same inputs, can do different things depending on events it does not control.

Nadal lists the usual sources. There is no shared "now"; two machines' clocks never agree exactly, so order between them is established only by messages. Nodes crash. Requests time out, and a timeout tells you nothing about whether the work happened. Messages are reordered, lost, or delivered twice, sometimes because you retried, sometimes because the network did. During a rolling deployment, old and new versions of the code run side by side.

Each of these is a branch. Two clients talking to one server already produce a tree of outcomes: the server answers the first, or the second, or one times out, or the request landed but the reply was lost. The tree widens with every step. A program is no longer one story but a garden of forking paths, and a bug may live on only one of them.

## What existing techniques catch

**Chaos testing** runs the real system while injecting faults. Jepsen, by Kyle Kingsbury, is the best-known example: it sends requests, records the results, and meanwhile crashes nodes, partitions the network, and skews clocks. Nadal calls it "tremendously successful" and notes that most of the dozens of systems Kingsbury has tested failed. Its limit is that it samples paths at random. You can run it for months and still miss a bug reachable in twenty steps.

**Proofs** establish that an invariant holds in the initial state and is preserved by every step. They are thorough, but Nadal points to the cost: much training and much time. IronFleet is his recommended example of a proved real-world system.

**Model checking** enumerates every reachable state, usually within a bound such as "all states within *n* steps." Because state counts grow exponentially, model checkers have traditionally checked a design, not the implementation. TLA+ is a specification language; TLC is its checker. You cannot run TLA+ in production. Leslie Lamport compares it to a blueprint: you cannot live in one, but it stops you building a house that cannot stand. The risk is that the house and the blueprint diverge.

## The bet Stateright makes

Stateright puts the checker inside your Rust code, usually in a unit test. You describe the system once, check it exhaustively, and then run the same code on a real network.

There are two ways to describe a system.

**The model abstraction.** A model is a state machine you define with a few pieces:

- `State`: a snapshot of the whole system.
- `Action`: a possible step.
- `init_states`: where the system can start (possibly more than one place).
- `actions`: given a state, every step that could happen next.
- `next_state`: what state a step leads to.
- `properties`: what must be true.

Properties come in three kinds. An **always** property must hold in every state (an invariant). A **sometimes** property must hold in at least one state, which checks that a good outcome is possible at all. An **eventually** property must become true on every path; the README marks this one experimental and incomplete.

**The actor abstraction.** An actor here is a deterministic state machine with its own state, an ID, and the ability to send messages and set timers. You write what it does on start, on receiving a message, and on a timeout. Stateright then supplies the network as part of the model, and you choose its behaviour: lossy or lossless, duplicating or not, ordered or unordered. Fewer assumptions find more bugs; more assumptions shrink the search.

A small example from Nadal's talk: two actors play ping-pong, each replying with a count one higher. Two properties:

- *Always*, the two actors' counts differ by at most one.
- *Eventually*, the count reaches a maximum.

On a lossless network, both hold. Make the network lossy and the checker refutes the second: the first serve is dropped, and the game hangs forever. That is the kind of path a random test may never take.

The same actors can run outside the checker. Stateright ships a small runtime that sends JSON over UDP. Nadal described it in 2021 as simplistic, unbenchmarked, and likely due for a rewrite, and named a Tokio runtime as needed for real adoption.

## Linearizability, built in

A system is **linearizable** if it behaves like a single-threaded reference implementation: a replicated queue should act like one plain queue, never returning stale or out-of-order values. Stateright lets you declare the reference ("this behaves like a register"), records the history of requests and replies, and checks that history against the reference in every explored path. The README also lists a sequential-consistency tester.

In the talk's live demo, Nadal took a working implementation of ABD, a replicated-register algorithm, and removed the line that set a sequence number. The checker found a path where a client read a stale value after a newer one had been written.

## The Explorer

Stateright Explorer is a web UI over the state space. It shows how many states have been checked, lists **discoveries** (property violations, and examples of sometimes-properties being met), and draws message sequence diagrams for actor systems.

Its distinctive feature is time-travel debugging. A reverse debugger lets you step backwards along the one path you recorded. Here you can step back and then choose a different next event, exploring the other branches. Nadal argues this helps you understand algorithms, not only debug them. Vitor Duarte, who used it, said comparable tooling does not exist for TLA+.

## Against TLA+

Stateright's book is direct about the trade.

TLC/TLA+ is better at:

- **Brevity.** TLA+ is more concise than Rust.
- **Expressiveness.** Arbitrary temporal properties, including fairness, and refinement mapping between models.
- **Symmetry reduction**, a technique for collapsing equivalent states. The book lists this as a TLC advantage; the README now lists it among Stateright's features.

Stateright is better at:

- **No drift.** Model and implementation can share code.
- **Reuse.** The whole Rust crate ecosystem, versus TLA+'s copy-paste-modify habit.
- **Speed.** It hashes each state to a 64-bit fingerprint, an idea Nadal took from a TLC paper, and attributes much of the gain to Rust packing data densely without pointer-chasing.
- **Sometimes properties and the Explorer.**

On a two-phase commit model, measured on the author's laptop, Stateright's lead grows with the state space:

| Resource managers | States | TLC | Stateright | Speedup |
| --- | --- | --- | --- | --- |
| 7 | 296,448 | 3 s | 1.697 s | 1.8X |
| 10 | 61,515,776 | 674 s | 54.709 s | 12.3X |

## What it is bad at

An audience member at the talk made the strongest objection: speed does not defeat state explosion. Faster checkers reach the same wall sooner. The remedy is abstraction, and TLA+'s sets and quantifiers make abstraction easier than low-level code. Nadal agreed in part. Stateright can check abstract models too, and raw speed is "necessary but not sufficient." He argued that ten seconds versus five minutes changes how often you iterate, and one day versus ten matters near a deadline. For checking real implementations at scale, he pinned his hopes on dynamic partial order reduction, a way of pruning redundant orderings, which he had not yet built.

Other gaps, as of 2021:

- Rust only, and it needs your source.
- No probabilistic or real-time checking; Nadal had not explored either.
- Actors could not crash and restart with stale state.
- Checking is parallel on one machine, not distributed.
- Small community, breaking changes before 1.0.

Byzantine faults (nodes that lie) are possible but manual: you model a compromised server as another kind of actor and define its misbehaviour.

Evidence from real systems is thin. Duarte ported part of a TLA+ model of IBC-rs, a blockchain communication library, to Stateright. It ran the real code, and throughput exceeded TLC, but only a subset of actions was ported, the property checked was trivial, and no bugs had been found. Nadal said himself that whether the approach scales to a complex cloud service is "yet to be seen."

## When to reach for it

Reach for Stateright when you are writing a distributed protocol in Rust (consensus, replication, commit) and want exhaustive checking of the code you will actually deploy, or when you are learning such protocols and want to watch them fail. Reach for TLA+ when you need concise abstract designs, rich temporal properties, or refinement. Reach for Jepsen when you have a running black box and no source. The three answer different questions, and a serious system may need more than one.

Figure · [Stateright's Model trait: a model declares its State and Action types and implements init_states, actions, next_state and properties.](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#figure-figure-1)

Figure · [Checking time for the two-phase commit model on the author's laptop, TLC against Stateright, on log scales. Stateright is faster at every size, and the gap widens as the state space grows.](https://berreta.franleplant.com/028/building-distributed-systems-with-stateright/#figure-figure-3)

## Original sources

- [Building Distributed Systems With Stateright](https://muratbuffalo.blogspot.com/2021/04/building-distributed-systems-with.html) · 2021-04-01
- [Building Distributed Systems With Stateright (talk)](https://www.youtube.com/watch?v=IXCS4r19Q5A) · 2021-03-31
- [Comparison with TLA+ - Building Distributed Systems With Stateright](https://www.stateright.rs/comparison-with-tlaplus.html)
- [GitHub - stateright/stateright: A model checker for implementing distributed systems.](https://github.com/stateright/stateright)
