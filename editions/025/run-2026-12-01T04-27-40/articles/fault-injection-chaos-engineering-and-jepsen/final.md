---
source_ids:
- principles-of-chaos-engineering-principles-of-ch-88244ac9
- published-as-ali-basiri-niosha-behnam-ruud-de-ro-e68af630
- jepsen-etcd-3-4-3-a01769e2
- consistency-f7fce31b
- elle-inferring-isolation-anomalies-from-experime-b9af0ea5
content_mode: guide
label: GUIDE
---

Fault injection means breaking a running system on purpose: killing machines, cutting network links, pausing processes, skewing clocks. You then check whether the system still does what it promised. There are two main schools. Chaos engineering, from Netflix, asks whether users still get service when parts fail, measured by a business metric such as video starts per second. Jepsen asks a narrower question: did the database keep the consistency guarantee it advertises? Both find failures that only appear in real, running, distributed software. Both are non-deterministic, so a failing run may not happen the same way twice. Both are only as useful as the guarantee you check against. A clean run tells you that the faults you injected, on the runs you made, did not break the property you measured. It says nothing about faults you did not think of.

## Why break things deliberately

A distributed system is a program spread over many machines that coordinate across a network. Each machine can fail on its own, and messages between them can be lost or delayed. Netflix's engineers put it plainly: "Even when all of the individual services in a distributed system are functioning properly, the interactions between those services can cause unpredictable outcomes."

Ordinary tests tend to follow the happy path: the execution where nothing goes wrong. Real systems leave it constantly. Disks fill, memory runs out, latency spikes "by several orders of magnitude," clients send malformed requests. The Netflix paper cites a study by Yuan and colleagues reporting that 92% of catastrophic system failures came from incorrect handling of non-fatal errors. The error was expected; the code that handled it was wrong.

Two Netflix failures show the kind of bug in question:

- A server slows under load. A client queues outbound requests in an unbounded local queue. The queue grows until the client runs out of memory and dies.
- A service behind a cache returns a transient error. The cache stores the error and serves it to every later caller.

Neither bug lives in a single program. Each lives in the interaction between two. You find them by running the interaction and making it go wrong.

## Chaos engineering: a hypothesis about steady state

Netflix defines chaos engineering as "the discipline of experimenting on a system in order to build confidence in the system's capability to withstand turbulent conditions in production." The method has four steps:

1. Define *steady state*: some measurable output that indicates normal behaviour.
2. Hypothesise that steady state will hold in both a *control group* (left alone) and an *experimental group* (subjected to the fault).
3. Introduce variables that reflect real events: crashed servers, failed disks, severed connections.
4. Try to disprove the hypothesis by finding a difference between the groups.

The key choice is the metric. Netflix uses SPS, stream starts per second, because it answers the question that matters: can users find something to watch and watch it? SPS varies slowly and predictably over a day, and engineers have learned what a normal wobble looks like. Fine-grained metrics such as CPU load or query time are watched during an experiment, and may end it early, but they do not define success. In the paper's words, chaos "verifies that the system does work, rather than trying to validate how it works."

**A small example from the paper.** The bookmark service remembers where you stopped watching. It is useful but not essential; if it fails, the player should start from the beginning. To test this, Netflix takes a small percentage of users and splits them into two groups. For the experimental group, every request to the bookmark service fails, injected by their Failure Injection Testing service (FIT). The control group is untouched. The hypothesis is that SPS stays about the same in both. If it does, the fallback works. If it drops, they have found a weakness to fix.

The best-known tools:

- **Chaos Monkey** randomly terminates virtual machines running production services. It runs only during working hours, so engineers can respond quickly.
- **Chaos Kong** simulates the loss of an entire AWS region. Netflix cannot actually take a region offline, so it redirects traffic as if the region had gone, and watches the results.
- **FIT** fails requests between services, sometimes only for chosen users.

The published principles add three more rules. Run experiments in production, because "it is never possible to fully reproduce all aspects of the system within a test context." Automate them to run continuously, because the system changes and confidence in old results decays; Chaos Monkey runs every weekday, Chaos Kong monthly. And minimise the *blast radius*, the share of real users who can be hurt, by limiting the experiment to a small slice of traffic.

## Jepsen: did the database keep its promise?

Chaos engineering checks availability as users feel it. Jepsen, Kyle Kingsbury's testing library and analysis series, checks correctness as a database defines it.

Every database makes a claim about its *consistency model*: the set of results it is allowed to return when many clients act at once. A few terms:

- **History**: the record of every operation clients sent, when each began and ended, and what came back.
- **Linearizable**: every operation appears to take effect at a single instant between its start and end, so a read always sees the latest completed write.
- **Serializable**: transactions appear to run one at a time in some order, though not necessarily the order they happened in real time.
- **Strict serializable**: both. Transactions appear to run one at a time, in an order consistent with real time.

A Jepsen test runs a cluster, has clients issue operations while faults are injected, records the history, and hands it to a checker that decides whether the history is legal under the claimed model.

**The etcd analysis (2020).** etcd is a key-value store built on the Raft consensus algorithm and used by Kubernetes to store cluster state. Jepsen tested version 3.4.3 on five-node clusters with network partitions, including partitions that isolated single nodes and partitions with overlapping majorities. It also crashed and paused nodes, deliberately targeted leaders, skewed clocks by up to hundreds of seconds, and added and removed members. The workloads were designed to make violations visible: registers checked with the Knossos linearizability checker, a growing set to measure stale reads and lost updates, lists appended inside transactions, locks, and watches.

The findings:

- **Key-value operations** "appear to be strict serializable," through every fault tried.
- **Watches**, streams of changes to a key, delivered every update in order. However, asking to watch from revision 0 meant "start after now," not "start from the beginning." This was undocumented.
- **Locks did not provide mutual exclusion.** Two clients could hold the same lock at once, "even in healthy clusters" with no injected faults. With one-, two-, or three-second lease lifetimes, violations generally appeared within minutes. In a test where five processes used a lock to protect updates to a shared set, with process pauses every five seconds, about 18% of acknowledged updates were lost.
- **A bug made it worse**: a client that waited for a lock was told it held the lock without anyone checking whether its lease was still valid. (A *lease* is a time-limited grant kept alive by the client's heartbeats.)
- **The documentation was wrong** about theory. It called sequential consistency "the strongest consistency guarantee available from distributed systems," which is false; linearizability is stronger and achievable.

The lock result is not really a bug in etcd. Kingsbury, drawing on Martin Kleppmann, argues that distributed locks are unsafe in principle. If a lock holder goes silent, the service must eventually release the lock or nothing can make progress. But a silent process may be slow rather than dead, and then two processes hold the lock. The remedy is a *fencing token*: a number that increases with each lock grant and is sent with every write. The protected resource rejects any write carrying a token lower than one it has already seen. In etcd, the revision of the lock key can serve as this token.

The report ends with the sentence that governs this whole family of techniques: "we can prove the presence of bugs, but not their absence."

## Reading the history: Elle

The hard part of Jepsen is often the checker, not the faults. Checking whether a history is linearizable is NP-complete, meaning the cost can grow exponentially with the number of concurrent operations. Knossos, Jepsen's linearizability checker, often timed out or ran out of memory after a few hundred transactions.

Elle, by Kingsbury and Peter Alvaro, avoids this by choosing operations that leave evidence. Each key holds a list, and each write appends a unique number. A read of `[1, 2, 3]` therefore reveals the entire order of writes to that key and which transaction made each one. Every observed history becomes something close to a ledger in which each entry names its author. From such reads, Elle builds a graph of dependencies between transactions, such as "T2 read what T1 wrote" or "T1 failed to see T2's write, so T1 came first." It then looks for cycles. A cycle means no single order of transactions could explain what clients saw, so the claimed isolation level has been violated. Finding cycles takes linear time; Elle checked histories of hundreds of thousands of transactions in tens of seconds.

An example from TiDB, which claimed snapshot isolation:

```
T1: read(34) → [2, 1],  append(36, 5),  append(34, 4)
T2: append(34, 5)
T3: read(34) → [2, 1, 5, 4]
```

T1 did not see T2's 5, so T1 came before T2. T3 shows T1's 4 landing after T2's 5, so T2 came before T1. Both cannot be true. The cause was an automatic retry feature, enabled by default, that re-applied a conflicting transaction's writes and ignored the conflict. Elle found anomalies in all four databases it was applied to in the paper: TiDB, YugaByte DB, FaunaDB, and Dgraph.

## What a green result covers

A clean chaos experiment says that the chosen metric held, for the chosen fault, on the traffic sampled during that window. A clean Jepsen run says that no checked history violated the stated model under the faults injected. Neither proves that the system is correct. Both depend on two choices you make in advance: which faults to try, and what "correct" means. Leave a fault off the list and it is never tested. Pick a vague guarantee and nothing can violate it.

## Strengths and weaknesses

**Good at:**
- Finding failures that arise only from real interactions: retry storms, bad fallbacks, cached errors, stale reads after a leader change.
- Testing the deployed system itself, including configuration, DNS, and client behaviour that no model reproduces.
- Exposing false claims. etcd's lock documentation and TiDB's default retries were both found this way.

**Bad at:**
- Reproducing results. Faults strike at slightly different moments each run, so a bug may appear once and then hide. Deterministic simulation, covered in the previous article, runs the system under a controlled scheduler so a failure can be replayed exactly; it trades realism for that control.
- Coverage. The fault space is enormous, and the Netflix paper notes that many failures need combinations of events rather than single ones.
- Working without a clear guarantee. Jepsen needs a precise consistency model to check against, and chaos engineering needs a steady-state metric that genuinely reflects user health.
- Safety in production. Chaos experiments cause some real harm, which is why blast radius matters.

## When to reach for it

Reach for chaos engineering when you run a service with fallbacks you have never seen fire, and you have a user-level metric with a predictable shape. Start small: one non-critical dependency, a small slice of users, working hours.

Reach for Jepsen-style testing when you depend on a database, queue, or coordination service for correctness, and particularly when you rely on locks, transactions, or "exactly once" claims. Read the vendor's stated guarantee first. If you cannot state the guarantee in one sentence, testing it is premature.

## With an agent at the keyboard

Agents now write much of the code that runs inside these systems, and they write it fluently on the happy path. That is precisely where the 92% figure says the danger is not. Agents are also well suited to the tedious parts of this work: listing plausible faults for a given architecture, writing workloads with unique values so that results can be traced, and walking a long history to explain a cycle in plain language. Your part is the judgement the tools cannot supply. You state the guarantee, choose the steady-state metric, cap the blast radius, and then ask of every green result what it was green about.
