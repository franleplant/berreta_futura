# Model checking a distributed protocol with Stateright

Berreta Futura · 2026-12-06 · GUIDE · Jonathan Nadal, Liangrun Da

[Article](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [The idea](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-the-idea)
- [The vocabulary](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-the-vocabulary)
- [A first model: one client, one server](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-a-first-model-one-client-one-server)
- [Taming the network](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-taming-the-network)
- [Seeking consensus](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-seeking-consensus)
- [Achieving linearizability: the ABD register](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-achieving-linearizability-the-abd-register)
- [Case study: Raft Lite](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-case-study-raft-lite)
- [Strengths and limits](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-strengths-and-limits)
- [When to reach for it](https://berreta.franleplant.com/028/getting-started-building-distributed-systems-wit/#section-when-to-reach-for-it)

Stateright is a Rust library that lets you write a distributed system as a set of actors and then run a model checker over it. A model checker does not sample random runs. It tries every order in which messages can arrive, be lost, or be repeated, up to a limit you set, and checks a property in every state it reaches. When a property fails, it hands you the exact sequence of steps that broke it. The Stateright book builds a replicated register four times. Each version fails in a new way until the last one passes. The cost is that your code must route every input and output through Stateright, and the number of states grows very fast.

## The idea

A distributed system is several computers talking over a network that can delay, reorder, drop, or duplicate messages. Its behaviour depends on which of these things happen, and in what order. The Stateright book calls each such moment a *decision point*. The possible runs therefore form a tree, and each node in it is one *state* of the whole system: every machine's memory plus every message in flight. The set of all reachable states is the *state space*.

Random fault injection, the approach Jepsen takes, walks a few branches of that tree. It has found bugs in etcd, PostgreSQL, Redis, and ZooKeeper. Stateright explores the tree branch by branch and backtracks at every fork. The book's claim is that it tests "all possible observable behaviors" within a given specification. A test samples the paths; a model checker walks them all.

The price, in the book's words, is that Stateright "needs to be embedded into the system's implementation." Jepsen can test any binary. Stateright can only check Rust code written against its API.

## The vocabulary

- **Actor**: an object that reacts to events, such as a message arriving or a timer firing. It updates its own state and emits outputs through `o: &mut Out<Self>`. A call like `o.send(dst, msg)` takes effect only after the handler returns.
- **Property**: a named check over a state. `Expectation::Always` means it must hold in every state; use it for safety rules such as "never return a wrong value." `Expectation::Sometimes` means it must hold in at least one state; it proves the model actually does something, such as a write succeeding.
- **Linearizability**: the system behaves as if each operation took effect instantly at some moment between its call and its reply. You must always say what it is linearizable *with respect to*. Here the answer is a single register: one cell holding one value.

## A first model: one client, one server

The server holds a `char`. `Put(id, v)` stores `v` and replies `PutOk(id)`. `Get(id)` replies with the current value. The test builds an `ActorModel` with one server and one client and checks one property:

```rust
.property(Expectation::Always, "linearizable", |_, state| {
    state.history.serialized_history().is_some()
})
```

**What the checker found.** The network may deliver a message more than once. The client writes `'A'`, then writes `'Z'`. The network then redelivers the old `Put(1, 'A')`, and a later `Get` returns `'A'`. From the client's side, a register just went back in time. There is one client and one server, and it still breaks.

## Taming the network

**The fix.** The server remembers every `(sender, request id)` pair it has handled and ignores repeats.

```rust
if state.delivered.contains(&(src, req_id)) { return }
```

With one server and one or two clients, all properties now pass.

**What still fails.** Add a second server and the checker finds a new trace. The client writes `'A'` to server 0 and `'Z'` to server 1, then reads `'A'` from server 0. The servers do not share data, so together they are not one register.

The network's rules decide which bugs exist, so they are part of the model. Stateright ships several networks: unordered with duplicates, unordered without duplicates, and ordered per sender and receiver pair. Liangrun Da notes a useful simplification: "As long as invariants do not check the network state, losing a message is indistinguishable from an unlimited delay."

## Seeking consensus

The book's third chapter tries the obvious replication scheme. A server that receives a `Put` forwards the value to every peer and replies `PutOk` only after all of them acknowledge it.

**What the checker found.** With two servers and two clients, every property holds. With three clients, it fails. The trace runs to thirteen deliveries. One client reads `'A'`, a concurrent write of `'C'` completes, and then another client reads `'B'`. No ordering of these operations fits a single register. Each server answers reads from its own copy, and the copies can disagree mid-write.

You would not find this by reading the code. To understand the trace, the book points to **Stateright Explorer**, a web UI started with `.serve("0:3000")` in place of `.spawn_dfs().join()`. It draws a sequence diagram of the failing run. It searches breadth-first, which tends to find shorter failing paths but uses more memory.

The book's planned chapter on Multi-Paxos is marked "not yet available."

## Achieving linearizability: the ABD register

The fourth chapter uses the ABD algorithm, from Attiya, Bar-Noy, and Dolev's paper "Sharing Memory Robustly in Message-Passing Systems." Two ideas carry it:

- **Quorums.** A quorum is a majority of servers. Any two majorities overlap in at least one server, so a read quorum always includes someone who saw the latest write quorum. The system keeps working while a minority of servers is unreachable.
- **Two phases for every operation.** In the *query* phase, the coordinator asks a quorum for its value and its *sequencer*, a logical clock paired with a server id that orders writes. In the *replicate* phase, a write sends its value with a slightly larger sequencer. A read sends back the value with the largest sequencer it saw, forcing the quorum to agree before the read returns.

```rust
let val = if let Some(val) = std::mem::take(write) {
    seq = (seq.0 + 1, id);   // write: bump the clock
    val
} else {
    read = Some(*val);       // read: re-replicate what we saw
    *val
};
```

**What the checker found.** Nothing. The model is set to a network that never duplicates messages:

```rust
.init_network(Network::new_unordered_nonduplicating([]))
```

| Setup | Unique states | Result |
|---|---|---|
| 2 servers, 2 clients | 544 | passes |
| 3 servers, 2 clients | 37,168,889 | passes; `--release` only, "may take up to several minutes" |

Two caveats. The result holds only under that no-duplicates assumption, and the book leaves handling redelivery as an exercise. And one extra server multiplied the state count by roughly 68,000.

## Case study: Raft Lite

Liangrun Da used Stateright to check Raft Lite, their own implementation of the Raft consensus algorithm. The design is worth copying. The algorithm runs behind a `Runner` trait. In production, a `RealRunner` drives it, and Da built a key-value database, StorgataDB, on top of that. For checking, a `CheckerRunner` collects the algorithm's outputs, and a thin `Actor` turns each one into a send or a timer. The checked code is the shipped code, not a hand-made copy of it.

The model allows crash-stop failures, where a node dies and never returns, for fewer than a majority of nodes, via `max_crashes`. Da writes that they "didn't find a way" to model crash-recovery, where a node restarts.

Two safety properties were checked:

- **Election Safety**: at most one leader per term.
- **State Machine Safety**: no two servers apply different entries at the same log index.

**What the checker found.** At depth 10, it explored 924,710 states, 259,150 of them unique, in about 3 seconds. It found no counterexamples, and printed example paths showing that an election and a log replication can complete. Da concludes the algorithm "is correct in the context of the specified properties." That conclusion is bounded by the depth limit and the failure model.

## Strengths and limits

**Good at:**
- Interleavings no human would think to test, such as the thirteen-step trace in chapter three.
- Exact, replayable failing paths instead of flaky logs.
- Checking the real Rust implementation rather than a separate spec, which is Da's main argument against using TLA+ alone.

**Bad at:**
- **State explosion.** Configurations must stay tiny, and depth often needs a cap. A pass means nothing broke *within those bounds*.
- **Intrusiveness.** All I/O must go through the actor API. A database call becomes messages such as `DbExec(...)` and `DbResult(...)`, with an adapter performing the real effect.
- **Assumptions.** A network or failure model that is too kind, such as no duplicates or no restarts, silently removes whole classes of bugs.
- **API churn.** The book warns of breaking changes before 1.0.

## When to reach for it

Use it when you are writing a protocol in Rust and correctness depends on message ordering: replication, leader election, deduplication, retries. Keep the protocol logic separate from I/O, as Raft Lite does. Write the safety property first, add a `Sometimes` property so you know the model is alive, start with the smallest configuration, and run tests with `--release`. For software you cannot modify, or that is not written in Rust, random testing in the Jepsen style remains the tool.

## Original sources

- [Getting Started - Building Distributed Systems With Stateright](https://www.stateright.rs/getting-started.html)
- [Taming the Network - Building Distributed Systems With Stateright](https://www.stateright.rs/taming-the-network.html)
- [Seeking Consensus - Building Distributed Systems With Stateright](https://www.stateright.rs/seeking-consensus.html)
- [Achieving Linearizability - Building Distributed Systems With Stateright](https://www.stateright.rs/achieving-linearizability.html)
- [Model Checking: Use Stateright to Formally Verify Raft Lite](https://liangrunda.com/posts/raft-lite-model-check/) · 2024-02-24
