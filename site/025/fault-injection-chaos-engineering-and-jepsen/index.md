# Fault injection, chaos engineering and Jepsen

Berreta Futura · 2026-12-01 · GUIDE · Kyle Kingsbury, Ali Basiri, Casey Rosenthal

[Article](https://berreta.franleplant.com/025/fault-injection-chaos-engineering-and-jepsen/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [Chaos engineering: the steady-state experiment](https://berreta.franleplant.com/025/fault-injection-chaos-engineering-and-jepsen/#section-chaos-engineering-the-steady-state-experiment)
- [Jepsen: did the database keep its promise?](https://berreta.franleplant.com/025/fault-injection-chaos-engineering-and-jepsen/#section-jepsen-did-the-database-keep-its-promise)
- [What a green result covers](https://berreta.franleplant.com/025/fault-injection-chaos-engineering-and-jepsen/#section-what-a-green-result-covers)
- [When to reach for it](https://berreta.franleplant.com/025/fault-injection-chaos-engineering-and-jepsen/#section-when-to-reach-for-it)
- [Agents and fault scenarios](https://berreta.franleplant.com/025/fault-injection-chaos-engineering-and-jepsen/#section-agents-and-fault-scenarios)

Fault injection means breaking a running system on purpose (killing machines, cutting network links, skewing clocks) and watching what happens. Chaos engineering, as Netflix practises it, runs these breakages as experiments in production. You state a measurable sign of normal behaviour, predict it will survive the fault, and try to prove yourself wrong. Jepsen takes the same idea to databases. It hammers a cluster with faults while clients run operations, records every request and response, and checks the record against the consistency promise the database makes. Both find failures that appear only when real machines and real networks misbehave together. Neither can reproduce a run exactly, and neither can prove a system correct. A pass means one thing only: these faults, during this run, did not break this stated property.

## Chaos engineering: the steady-state experiment

Netflix began with Chaos Monkey, a service that randomly picks virtual machines running production services and terminates them. It runs only during working hours, so engineers are at their desks when something fails. The team later added Chaos Kong, which simulates the loss of an entire Amazon EC2 region, and Failure Injection Testing (FIT), which makes requests between services fail.

From this work, Netflix's chaos team (Basiri, Behnam, de Rooij, Hochstein, Kosewski, Reynolds and Rosenthal, writing in *IEEE Software* in 2016) set out a four-step method, published as the *Principles of Chaos Engineering*:

- Define the **steady state**: a measurable output of the whole system that indicates normal behaviour.
- Hypothesise that the steady state will continue in both a **control group** (left alone) and an **experimental group** (subjected to the fault).
- Introduce real-world events: crashed servers, failed disks, severed connections.
- Try to disprove the hypothesis by looking for a difference between the two groups.

At Netflix the steady-state metric is **SPS**, stream starts per second: how many users press play and get video. It moves slowly and predictably over a day, and engineers have learned to tell normal wobble from trouble. The authors stress that this metric is measured at the system's edge, where users meet it. CPU load or query latency are watched during an experiment, and may stop it early, but the hypothesis is not written in their terms. The aim is to confirm that the system works, not to explain how it works.

The Netflix authors give a hypothetical example. The bookmark service remembers where a viewer stopped. It is useful but not essential. To test whether its failure hurts streaming, they would take a small percentage of users, split them into control and experimental groups, and fail every bookmark request for the experimental group. If SPS stayed roughly equal across both groups, the fallback works: videos simply start from the beginning. If SPS dropped, they would have found a weakness before it reached everyone.

Two further principles shape how the experiments run.

**Run in production.** Netflix argues that test environments never match production exactly: synthetic clients behave differently from real ones, and DNS configuration differs. Where real injection is impossible or too risky, they simulate the event. Netflix cannot take an Amazon region offline, so it redirects traffic as if the region had gone down.

**Automate, and minimise the blast radius.** The **blast radius** is the set of users an experiment can hurt. Keep it small by limiting experiments to a subset of users. Automate the experiments, because the system changes continuously and, in the authors' words, "our confidence in the results of past experiments decreases over time."

## Jepsen: did the database keep its promise?

Chaos engineering asks whether users can still do what they came to do. Jepsen, Kyle Kingsbury's testing library and analysis practice, asks a narrower and stricter question: did the database return answers its own guarantee allows?

That guarantee is a **consistency model**: a safety property that declares which **histories** (complete records of operations and their results) a system may legally produce.

A Jepsen test has three parts. Clients run a workload of reads, writes and transactions. A fault injector partitions the network, crashes or pauses nodes, and skews clocks. A checker then examines the recorded history for any result the model forbids.

The etcd 3.4.3 analysis shows the method. Etcd is a key-value store built on the Raft consensus algorithm, and systems such as Kubernetes use it to store cluster metadata. Kingsbury ran five-node clusters and injected:

- **Network partitions**: links cut so that some nodes cannot reach others, including majority/minority splits and overlapping majorities.
- **Crashes and process pauses**: a paused process is frozen and then resumes, unaware that time has passed.
- **Clock skew**: node clocks set wrong by up to hundreds of seconds.

For key-value operations, Kingsbury observed "nothing but strict-serializable consistency" under every fault: transactions behaved as if run one at a time, in an order that respects real time. Watches (streams of changes to a key) appeared to deliver every update in order. Locks were a different matter.

Etcd offers distributed locks bound to a **lease**, a claim that expires after a **TTL** (time to live) unless the client keeps renewing it. Jepsen found that two clients could hold the same lock at once, even in healthy clusters with no injected faults. With 1-, 2- and 3-second TTLs, locks generally failed to provide mutual exclusion after a few minutes. In a test where locks guarded updates to a shared set, with two-second TTLs, five processes and a pause every five seconds, about 18% of acknowledged updates were lost. A bug made matters worse: a client waiting for a lock was not re-checked for a valid lease before being told it held the lock.

The deeper point, which Kingsbury credits to Martin Kleppmann, is that distributed locks are fundamentally unsafe in an asynchronous system. If a lock holder goes silent, the service must eventually release the lock or nothing progresses. The holder may be slow rather than dead. The fix is to make the protected resource safe on its own, for example with a **fencing token**: a number that increases with each lock grant, which the resource checks so that an operation carrying an older token is refused. In etcd, the revision of the lock key can serve as that token. A lock that can be held twice protects nothing that cannot already protect itself.

## What a green result covers

A passing chaos experiment says that the chosen steady-state metric held, for the users in the experiment, under the faults injected, during that window. It says nothing about faults not tried, nor about next month's code.

A passing Jepsen run says that the checker found no forbidden pattern in the histories recorded. Kingsbury states the limit plainly: "we can prove the presence of bugs, but not their absence." The etcd report also lists what it left untested: deletes in depth, range queries, multi-key watches, disk corruption.

Both techniques are **non-deterministic**: the same test, run twice, interleaves differently. Each run walks one path through an enormous space of possible orderings, and a bug seen once may not return on request. This is the main contrast with deterministic simulation, covered in the previous piece, which replays a run exactly from a seed. Fault injection gives up that control in exchange for real machines, real kernels and real networks. It can find what a simulation's model of the world left out.

Both also need a precise statement of what correct means. Chaos needs a steady-state metric that tracks what users actually experience. Jepsen needs a consistency model the vendor has committed to. Without one, you are left with a heap of logs and no way to judge them.

## When to reach for it

Reach for chaos engineering when you run a service and want evidence that its fallbacks, retries and failovers work under real traffic. Start where Netflix started: one fault, one metric, a small group of users.

Reach for Jepsen-style testing when correctness depends on a datastore, queue or coordination service keeping a specific promise, or when you are building one. If you use a distributed lock for safety rather than for performance, test it, or switch to fencing.

## Agents and fault scenarios

Coding agents now write much of the code that runs these systems, and both halves of this work suit them. An agent can propose fault schedules drawn from your postmortems, configure the fault injector, and read a recorded history to find the operations that broke the guarantee. The step it cannot take for you is choosing the guarantee. Decide which metric matters to users and which consistency model the system promises, then ask the agent to try to break that. When the result comes back clean, ask which faults it covered and which it did not.

## Original sources

- [Principles of Chaos Engineering](https://principlesofchaos.org/) · 2019-03-01
- [Chaos Engineering](https://arxiv.org/pdf/1702.05843)
- [Jepsen: etcd 3.4.3](https://jepsen.io/analyses/etcd-3.4.3) · 2020-01-30
- [Consistency](https://jepsen.io/consistency)
- [Elle: Inferring Isolation Anomalies from Experimental Observations](https://arxiv.org/pdf/2003.10554)
