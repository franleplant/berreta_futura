---
source_ids:
- what-s-the-big-deal-about-deterministic-simulati-1eea3b7a
- deterministic-simulation-testing-how-it-works-an-719df2c2
- simulation-and-testing-foundationdb-8-0-1-docume-6504a74c
- deterministic-simulation-testing-for-async-rust-8caa0dec
- a-descent-into-the-v-rtex-978fdbf2
content_mode: guide
label: GUIDE
---

Deterministic simulation testing (DST) runs a whole distributed system inside one process, on one thread, with a fake clock, a fake network, a fake disk and a single seeded random number generator. A test harness drives it with random traffic, breaks things on purpose, and checks that the system never enters a bad state. Because every random choice flows from one number, the seed, any failure can be replayed exactly by running the same seed again. The method finds rare concurrency and failure bugs before users do. It costs a great deal: the code must be built for it, or run on a special deterministic machine, and someone still has to write the traffic and the checks.

## The problem

A distributed system is a program spread over several machines that talk over a network. Its bugs often depend on timing: a message arrives late, a disk write fails, a node restarts at the wrong moment. Such bugs may appear once in a million runs and never again. A failure you cannot reproduce is very hard to fix.

The ideal test target, as one DST practitioner puts it, is a pure function: same input, same output, every time. DST tries to make a whole cluster behave like one.

## What must be tamed

A program is *deterministic* if the same inputs always produce the same execution. S2, a company that built DST for its Rust codebase, lists four things that break determinism:

- **Execution.** Several threads interleave unpredictably. DST runs everything on one thread.
- **Entropy.** Random numbers come from many places. DST draws them all from one generator with a known seed.
- **Time.** Real clocks differ between runs. DST uses a simulated clock that moves only when the simulator says so.
- **I/O.** Real networks and disks behave differently each time. DST replaces them with fakes that the simulator controls.

None of this forbids randomness or time. It means the code must *receive* its clock and its random source from outside, instead of reaching for global ones. In practice this is dependency injection, or passing them as plain parameters:

```
def start(clock, seed):
  # business logic

def main():                  # production
  start(real_clock(), time.now())

def sim_main():              # simulation
  seed = env.DST_SEED or time.now()
  start(sim_clock(), seed)   # on failure, print the seed
```

The single thread forces a second rule. If code uses blocking I/O, where a call waits until the disk or network answers, then one thread can run only one thing at a time, and a whole class of concurrency bugs disappears from view. So DST code uses *asynchronous* I/O: calls that return at once and resume later, which lets many simulated tasks interleave on one thread under the simulator's control.

## A small example

Here is a file reader with a bug, adapted from an example by Phil Eaton:

```
def read_file(io, name, out):
  f = await io.open(name)
  buf = [4096]u8{}
  while true:
    err, n = await f.read(&buf)
    if err == EOF:
      out.append(buf[0:len(buf)])   # bug
      return
    if err: throw err
    out.append(buf[0:len(buf)])     # bug
```

A real disk usually fills the buffer, so ordinary tests pass. The simulator's fake disk returns a random number of bytes on each read, between zero and the buffer size, drawn from the seeded generator. The check is simple: what came out must equal what was on the fake disk. Sooner or later a seed produces a short read, the reader copies stale bytes, and the check fails. The fix is `buf[0:n]`. The seed that exposed it reproduces the failure on demand.

This is *property testing*: instead of one hand-picked input, generate many random inputs and check a rule that must always hold. DST applies it to whole executions.

## Scaling up to a cluster

The same idea extends to a system of several nodes, provided the system is self-contained, for instance one that embeds its own consensus library. Run three nodes in one process. Route their network and disk calls through the simulator. Then the harness can:

- **inject faults**, meaning unhappy-path events such as failed writes, dropped messages, added latency, or a node crashing and restarting;
- **run a workload**, the stream of client operations the test sends, such as random inserts at random nodes;
- **check invariants**, rules that must always hold, such as "every acknowledged write is still readable."

Eaton notes the limit plainly: this is close to impossible if your system is your application plus Kafka plus Postgres plus Redis.

FoundationDB, where the practice was developed, simulates whole clusters this way: machines, drives (including drives filling up), the network, and failures at network, machine and datacenter level. Its engineers held an informal contest for the nastiest fault pattern. The winner, "swizzle-clogging," picks a random set of nodes, stops their network connections one by one over a few seconds, then restores them one by one in random order. FoundationDB says this pattern seems particularly good at finding deep issues that only happen in the rarest real-world cases.

Simulated time also runs faster than real time. A timeout of thirty seconds costs nothing if the clock simply jumps ahead. FoundationDB reports that its simulation runs tens of thousands of simulations every night, and estimates it has run the equivalent of roughly one trillion CPU-hours of simulation.

## Two routes to determinism

**Build for it.** Design the system so every nondeterministic part is pluggable, as FoundationDB did with its own async runtime, Flow, and as TigerBeetle did. Antithesis, a DST company, calls this generally impractical for systems already in production, because the system and its dependencies must all be built with DST in mind.

Retrofitting shows why. S2 used Tokio's single-threaded mode and paused clock, plus Turmoil, a simulated network for Tokio. Runs were still not deterministic: failures in CI would not reproduce on their Macs. The culprits included timestamps inside HTTP packets and Rust's `HashMap`, which randomizes its hashing to resist attacks. Each dependency was a possible source of threads, randomness or real time. S2 finally overrode low-level system functions (`getrandom`, `clock_gettime` and others) to route them through the simulator, and added a "meta test" in CI that runs the same seed twice and compares the detailed logs byte for byte.

**Run on a deterministic machine.** A *hypervisor* runs whole virtual machines. Antithesis runs ordinary, unmodified software inside a deterministic one, so threads and system calls become reproducible without redesign. External dependencies must still be mocked.

Eaton adds that tools such as Hermit and rr do something similar for multi-threaded code but have limited fault injection, and do not run on macOS or ARM. He also notes that, apart from Antithesis, most practitioners ignore small leftover sources of nondeterminism, such as certain CPU instructions. Determinism, he concludes, remains a spectrum.

## A green run is green about what

A passing DST run says this: for the seeds tried, under the faults injected, with the workload sent, the checks written never failed, in the code inside the simulation.

Each clause is a boundary.

- **The edges.** Whatever you swapped for a fake was not tested. The real network code, the real disk code, the real client bindings sit outside. Even Antithesis cannot test integration with external systems you mocked.
- **Your fault model.** The fake disk fails only in ways you imagined. If you never modelled corrupt or misdirected writes, the simulation never produced them.
- **Your workload and checks.** DST explores only what the workload drives it toward, and catches only what the invariants catch.
- **Coverage.** Will Wilson, who worked on FoundationDB's simulator and co-founded Antithesis, warns that "it's terrifyingly easy to build a DST system that appears to be doing a ton of testing, but actually never explores very much of the state space." Branch coverage, he says, is usually a poor signal for these systems. Antithesis uses "Sometimes assertions," which check that interesting conditions do occur at least sometimes. He describes the work of tuning a simulator as resembling "science more than it does engineering."

The seed in the log is a key to one history among countless possible ones. The simulator opens only the doors your workload walks toward.

## Costs and limits

- **Design cost.** Code must be single-threaded, async and injectable, or run on a hypervisor.
- **Seeds decay.** A seed replays a bug only while the code stays the same. After a change, the same seed may follow a different path. Eaton suggests turning a failing run into a fixed integration test that describes the scenario.
- **Compute.** Because seeds decay, the simulator must keep running on every change. S2 runs its DSTs on every PR and commit, plus thousands of nightly trials.
- **Not the whole picture.** TigerBeetle, a heavy DST user, built Vortex, a deliberately *non-deterministic* test that runs real release binaries through a faulty TCP proxy and kills or pauses replicas. It covers the network, storage and client-binding code that the simulation stubs out. In its first four months it found two bugs.

The payoff is real. S2 reports 17 notable bugs found by DST, from API nuances to deadlocks. Wilson says of FoundationDB that they "found all of the bugs in the database. I know, I know, that's an insane thing to say. It's kind of true though," with one or two customer-reported bugs in the company's history.

## When to reach for it

Reach for DST when correctness depends on concurrency, coordination and recovery from failure: distributed databases, consensus protocols, financial transaction engines, workflow systems. It pays most when built in early, when the system is self-contained, and when a rare bug would be expensive.

It is a poor fit for thin glue between external services, since nearly everything would be mocked, and for code with no concurrency or failure handling worth testing. Pair it with tests from the outside in, as TigerBeetle does, to cover the edges it cannot reach.

## Agents and the seed

This part is the editors' argument, not a claim made by the practitioners quoted above. As agents write more code, DST becomes more useful in two ways.

First, the hard human labour in DST is writing workloads, fault schedules and invariants. These are well specified tasks an agent can draft: "generate random transfers between accounts, crash a replica one time in four, assert that total balances never change." A human still has to judge whether the invariants say what matters and whether the workload reaches the interesting states.

Second, a seed turns a flaky failure into a fixed reproduction. An agent can rerun it, add logging, bisect and try fixes against the same execution each time, instead of guessing at a bug it saw once.

When an agent reports a green simulation, ask the questions above. Which seeds, how many? Which faults? Which invariants? What was mocked? A passing run covers those things and nothing beyond them.
