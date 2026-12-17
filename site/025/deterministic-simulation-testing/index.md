# Deterministic simulation testing

Berreta Futura · 2026-12-01 · GUIDE · Phil Eaton, Shikhar Bhushan, Oskar Wickström

[Article](https://berreta.franleplant.com/025/deterministic-simulation-testing/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [The problem it solves](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-the-problem-it-solves)
- [What makes a run non-deterministic](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-what-makes-a-run-non-deterministic)
- [A tiny example](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-a-tiny-example)
- [How the practitioners did it](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-how-the-practitioners-did-it)
- [What it is bad at](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-what-it-is-bad-at)
- [Green about what](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-green-about-what)
- [When to reach for it](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-when-to-reach-for-it)
- [Why it matters with agents writing code](https://berreta.franleplant.com/025/deterministic-simulation-testing/#section-why-it-matters-with-agents-writing-code)

Deterministic simulation testing (DST) runs a whole distributed system inside one thread of one process. The clock, network and disk are fakes the test controls, and every random choice flows from a single number, the seed. The test drives a workload through the system, injects faults such as dropped packets, slow disks and crashed nodes, and checks invariants as it goes. When a check fails, you rerun the same seed and get the same failure, step for step. This turns rare concurrency and failure bugs from ghosts into ordinary bugs. The price is that the code must be built for it, or run on a deterministic hypervisor, and someone still has to write a good workload and good checks. FoundationDB pioneered the practice; TigerBeetle, Antithesis and S2 carry it on.

## The problem it solves

A distributed system is several programs talking over a network, each with its own clock, disk and scheduler. Bugs in such systems depend on timing: which message arrived first, which write was half finished when the power went. You see the failure once in CI and never again. Each run is one path through a maze of possible orderings, and conventional tests walk the same short corridor every time.

The ideal test is a property test of a pure function. A pure function always gives the same output for the same input. A property test feeds it many random inputs and checks a rule that must always hold. DST tries to make a distributed system behave like that pure function, so that the same seed produces the same run.

## What makes a run non-deterministic

S2's engineers list four things that must be tamed:

- **Execution.** Threads interleave differently on every run. DST runs everything on a single thread.
- **Entropy.** Random number generators (RNGs) must all start from a known seed.
- **Time.** No reading the real clock. Time is a number the simulator advances.
- **I/O.** No talking to anything outside the simulation. The network and disk are simulated.

"Controlling" a clock or a seed is dependency injection: the code receives its clock and seed from a caller instead of reaching for global ones. The program gets two entry points. In production, `main()` passes the real clock. In the simulator, it passes a fake one and a seed taken from an environment variable, or from the current time if none is given, and prints that seed whenever a run fails.

```
def main_sim():
    seed = env.DST_SEED or time.now()
    try:
        app.start(sim_clock(), seed)
    except Exception:
        print("Bad execution at seed:", seed)
        raise
```

## A tiny example

Here is a file reader with a bug:

```
def read_file(io, name, out):
    f = await io.open(name)
    buf = bytearray(4096)
    while True:
        err, n = await f.read(buf)
        if err == EOF:
            out.extend(buf[0:len(buf)])
            return
        if err:
            raise err
        out.extend(buf[0:len(buf)])   # bug: should be buf[0:n]
```

On a real disk, reads usually fill the buffer, so the bug hides. The simulator supplies a fake disk of random bytes whose `read` returns a random number of bytes between zero and the buffer size, as real systems may. It then asserts that what came out equals what went in. Soon some seed produces a short read, the assertion fails, and the seed is printed. Rerun it and the same short read happens at the same moment. The fix is `buf[0:n]`.

## How the practitioners did it

**FoundationDB** built its simulator into Flow, its own asynchronous C++ runtime, which runs either in production mode or in deterministic simulated mode. It simulates a whole cluster in one process: machines, drives (including full drives), network, and failures at the machine, network and datacenter levels. Its team reports running tens of thousands of simulations every night and estimates the equivalent of roughly one trillion CPU-hours of simulation. Their favourite fault is "swizzle-clogging": pick a random subset of nodes, stop their network connections one by one over a few seconds, then restore them one by one in random order. They say it is particularly good at finding deep issues that only happen in the rarest real-world cases, and that it seems unlikely they could have built FoundationDB without simulation.

**Antithesis** takes the other road. Instead of rewriting software to be pluggable, it runs ordinary software inside a deterministic hypervisor, a virtual machine whose every behaviour, thread scheduling included, is reproducible. External dependencies must still be mocked.

**S2**, a Rust service built on the Tokio async runtime, shows how hard the pluggable road can be with a large library ecosystem. Tokio can run single-threaded, with a paused clock and a seedable internal RNG. The Turmoil library supplied a simulated network. Yet runs still diverged between CI and their Macs. Trace logs showed timestamps inside HTTP packets. Rust's `HashMap` randomises its hashing to resist denial-of-service attacks, inside dependencies they did not control. They finally overrode the C library's randomness and clock functions (`getrandom`, `clock_gettime` and others) so that even unknown dependencies drew from the simulator. To keep it that way, CI runs a meta-test: run the same seed twice and compare the logs. They run DST on every PR and commit and in thousands of nightly trials, and count 17 notable bugs found, deadlocks among them.

## What it is bad at

**It tests the code you kept, not the code you swapped out.** The fake disk and fake network are not the real ones. The real network layer, the real storage layer and the bindings to other languages go untested. TigerBeetle built a separate, deliberately non-deterministic harness, Vortex, to run real binaries through a fault-injecting TCP proxy. In its first four months it found two bugs, one in client code that DST did not cover.

**Your fakes are only as good as your knowledge of reality.** If you never imagined misdirected writes or corrupted reads, the simulator never produces them. The upside is that you can turn up rare faults on purpose, and run whole batches with unusually high latency or corruption.

**The workload is yours to write.** Even on Antithesis, someone must decide what the system does during the test. Will Wilson, who worked on FoundationDB's simulator, warns that it is "terrifyingly easy to build a DST system that appears to be doing a ton of testing, but actually never explores very much of the state space," and that branch coverage, the share of code branches executed, is usually a poor signal. FoundationDB and Antithesis use "sometimes assertions": checks that an interesting situation was reached at least once, so silence can be told apart from safety. Most of FoundationDB's simulator work, he says, was hunting for what tests were not covering, which "often resembles science more than it does engineering."

**Seeds rot.** A seed reproduces a bug only while the code stays the same. Change the code and the seed may wander elsewhere. A failing seed can be converted into an integration test that describes the precise scenario.

**It costs compute and design.** You must keep running new seeds, because every change opens new paths. And the code must be designed for injection from the start, which Antithesis calls generally impractical for systems already in production.

## Green about what

A passing DST run says: under this seed, with these fakes and this workload, these invariants held. It says nothing about faults your fakes cannot produce, code you stubbed out, integration with Postgres or Kafka, or states your workload never reached. Many green seeds mean the explored region is clean. They do not tell you how large that region is.

## When to reach for it

Reach for DST when correctness depends on ordering, timing and failure: databases, consensus protocols, replication, financial ledgers, workflow engines. Reach for it early, while you can still design every clock, RNG and I/O call to be injectable, or when a deterministic hypervisor is available. It fits poorly when your system is mostly glue between external services you cannot run in-process, or when the language runtime fights you.

## Why it matters with agents writing code

An agent can write the parts of DST that humans find tedious: fake disks with long fault menus, workloads, invariant checks, sometimes assertions. More importantly, a failing seed is a perfect bug report for an agent. It can replay the run, add logging, bisect and verify a fix against the identical history, instead of guessing at a flake it saw once. A seed is a history you can hand to someone.

The judgement stays with you. Ask the agent what its fakes cannot do, which invariants it checks, and which interesting states were actually reached. A green suite from an agent is green only about what it simulated.

## Original sources

- [What's the big deal about Deterministic Simulation Testing?](https://notes.eatonphil.com/2024-08-20-deterministic-simulation-testing.html) · 2024-08-20
- [Deterministic simulation testing - how it works and when to use it](https://antithesis.com/docs/resources/deterministic_simulation_testing/)
- [Simulation and Testing — FoundationDB 8.0.1 documentation](https://apple.github.io/foundationdb/testing.html)
- [Deterministic simulation testing for async Rust](https://s2.dev/blog/dst) · 2025-04-02
- [A Descent Into the Vörtex](https://tigerbeetle.com/blog/2025-02-13-a-descent-into-the-vortex/) · 2025-02-13
