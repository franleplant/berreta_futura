---
source_ids:
- conceptual-overview-learn-tla-e4833a30
- use-of-formal-methods-at-amazon-web-services-f8f24a80
- getting-into-formal-specification-and-getting-my-4d20c9a8
- reasoning-about-distributed-protocols-with-smart-0289e885
- how-we-continuously-validate-formal-specificatio-07fc94e0
- what-tla-can-and-can-t-check-b32f4bb2
content_mode: guide
label: GUIDE
---

Model checking verifies a design, not code. You describe a system as states, the steps allowed between them, and a property that must always hold, such as "no account goes negative." A tool called a model checker then tries every possible ordering of those steps inside limits you set. If any ordering breaks the property, it returns the shortest sequence of steps that does so. This finds deep concurrency and protocol bugs before any code exists; engineers at AWS used it to find a data-loss bug that took 35 steps to trigger. The limits are real. It checks the model, not the program. It checks small, bounded worlds. It can only check properties you can write down. Keeping the model and the code in agreement is a separate job, and a growing one.

## The bug testing misses

Hillel Wayne, who teaches TLA+, starts with a bank transfer:

```
def transfer(from, to, amount)
  if (from.balance >= amount)  # guard
    from.balance -= amount;    # withdraw
    to.balance += amount;      # deposit
```

The guard stops overdrafts. Now allow two transfers at once, and let their steps interleave. Alice has $6 and sends Bob $3 and $4. Both guards run before either withdrawal: 3 is less than 6, and 4 is less than 6. Both withdrawals then run, and Alice ends at −$1.

Most orderings are harmless. Only a few are fatal, which is why tests rarely hit them. The same problem affects fixes. If you add a lock and the bug stops appearing, Wayne asks whether you solved it or only made it rarer. Without exploring every ordering, you cannot tell.

## States, steps, and properties

TLA+ is a language for describing systems this way. Its vocabulary is small:

- **Specification (spec):** a precise description of what the system can do.
- **State:** the value of every variable at one moment.
- **Action:** one allowed step from a state to a next state.
- **Behavior:** one possible run, written as a sequence of states.
- **Property:** a requirement that every behavior must meet.
- **Invariant:** a property that must be true in every state of every behavior. "No account is negative" is one.
- **Model:** the bounds you choose for a check, such as two accounts, balances up to $10, and two transfers.
- **Model checker:** the program that generates every behavior within the model and tests each one. The standard one is called TLC.

A spec is not a program that runs once. It describes every history the system could have, and the checker reads all of them. A single history that breaks the property is enough to fail the check.

## A spec you can read

Here is Wayne's transfer spec, trimmed. It is written in PlusCal, a pseudocode-like language that translates automatically into TLA+.

```
variables acct \in [People -> Money];

define
  NoOverdrafts == \A p \in People: acct[p] >= 0
end define;

process wire \in 1..NumTransfers
variables amnt \in 1..5; from \in People; to \in People;
begin
  Check:
    if acct[from] >= amnt then
      Withdraw: acct[from] := acct[from] - amnt;
      Deposit:  acct[to]   := acct[to] + amnt;
    end if;
end process;
```

Four details explain it:

- `==` means "is defined as."
- `[People -> Money]` is the set of all ways to give each person a balance. With two people and balances from 1 to 10, that is 100 starting states, and the checker explores from every one of them.
- `\A p \in People:` means "for every person p." `NoOverdrafts` is the invariant.
- Each label (`Check`, `Withdraw`, `Deposit`) marks one atomic step, meaning a step nothing can interrupt. Between labels, another transfer can run. This is how the spec represents the race.

Wayne marks this spec as failing. Run it with one transfer and it passes. Run it with two and TLC reports a violation, with an **error trace**: the exact sequence of states that leads to the overdraft. TLC explores states breadth-first by default, so the trace it returns is a shortest one. A natural repair is to make the check and the withdrawal a single atomic step, then run the checker again. You do not have to trust the repair; the checker tests it.

The numbers can become parameters (`CONSTANTS People, Money, NumTransfers`), so one spec can be checked under several models.

## What AWS found

In a 2014 paper, Chris Newcombe and five colleagues reported that AWS engineers had used TLA+ since 2011 on 10 large, complex systems. "In every case TLA+ has added significant value," they wrote, either by finding bugs they were sure they would not have found otherwise or by giving them the confidence to make aggressive performance optimizations.

Three cases show the pattern:

- **DynamoDB.** The checker found a bug that could lose data under a particular sequence of failures and recoveries. The shortest trace was 35 high-level steps. The bug had passed design reviews, code reviews, and testing.
- **A known bug in S3.** An engineer spent two weeks learning TLA+ and writing a spec for an algorithm with a known subtle bug. TLC found it in seconds. The team's reviewed fix still failed, by a different trace. A stronger fix passed.
- **Learning cost.** Engineers "from entry level to Principal" learned TLA+ from scratch and got useful results in two to three weeks.

To win over colleagues, the authors described TLA+ as "exhaustively testable pseudo-code" and avoided the words "formal," "verification," and "proof."

## Green about what?

A passing check says one thing: in this model, within these bounds, every behavior satisfies these properties. Each part of that sentence leaves something out.

**The model, not the code.** The AWS engineers were asked how they know the code implements the verified design. Their answer: "we don't." They argued that the method still helps. A broken design almost guarantees broken code, and a good invariant tells you which assertions to put in the code.

**These bounds.** Two transfers is not two thousand. Wayne notes that a passing model does not guarantee a correct spec, but that "empirically… most errors appear with very small scopes." Exhaustive checks can still be slow. The team behind Microsoft's Confidential Consortium Framework (CCF) reported checks that took days. For CI they switched to simulation, a weighted random walk through the states, which they found surprisingly effective at finding violations quickly.

**These properties.** The checker only tests what you wrote down. AWS's table of results includes a lock manager where they "failed to find a liveness bug as we did not check liveness." A **safety** property says something bad never happens. A **liveness** property says something good eventually happens. Check only safety and a system that does nothing will pass.

Wayne lists what TLA+ cannot express natively:

- Anything you cannot state in logic, such as "recognizes birds."
- Properties that span several steps, such as "delete then undo restores the original."
- Real time and floating-point behavior.
- Reachability: "some behavior reaches P," such as proving a game is winnable.
- **Hyperproperties**, which compare several behaviors at once. Examples include "power-saving mode never uses more energy than normal mode," many security properties, and statistical claims like "the 95th-percentile response time is 5 ms."

Workarounds exist, such as history variables or running two copies of a spec side by side. Wayne calls them hacks: they take cleverness, they inflate the state space, and they make specs harder to read.

The AWS authors also name a class of failure the method cannot reach. A brief server slowdown causes client timeouts, which cause retries, which add load, which deepen the slowdown. No logic is wrong and the system eventually makes progress, but customers see an outage. They knew of no feasible way to model it.

## The learning curve, and agents

Marc Brooker, who has used TLA+ on EBS, Lambda, and distributed databases at AWS, says it takes effort to learn and needs "some math. Not a lot": just logic and basic set theory. He finds the syntax and whitespace rules off-putting, and he reaches for TLA+ only every couple of months. His advice is to start with a problem that clearly needs to be right.

Coding agents can now absorb much of that cost. Wayne reports that Boris Cherny, who created Claude Code, said Opus was able to use TLA+ to find race conditions. Wayne welcomes the interest but warns against the idea that formal methods will solve agentic development "once and for all." The agent can write the syntax. Deciding what must be true, and reading the trace, remains your job. A useful request names all three parts: the actions, the invariant, and the bounds. For example: "Model these transfers as concurrent processes, check `NoOverdrafts` with two and three transfers, and show me any error trace."

## When to reach for it

Use model checking when:

- Several actors share state concurrently or across a network.
- Failures, retries, and reorderings interact.
- Logic has to converge from several sources of truth.
- Being wrong would corrupt data or break a security boundary.

It pays most before code exists, and again before a risky change. AWS engineers used existing specs to test whether removing a lock or weakening a message-ordering rule was safe.

Do not use it for performance under load, statistical guarantees, or simple single-threaded logic that ordinary tests already cover.

## Keeping the model honest

A spec describes the system as it was when someone wrote it, and code keeps changing. Two recent efforts check the running code against the spec.

**Trace validation (CCF).** Heidi Howard and the CCF team added optional logging of internal state at key points in their consensus code. They then used TLC to check that each logged run is a behavior the spec allows. They found bugs in the spec that were not in the code, and the reverse. The hard part was that the code and the spec took steps of different sizes, which they call different "grains of atomicity." Across the project they found six consensus bugs, five of safety and one of liveness, before they reached production.

**Runtime monitors (Datadog).** Datadog built FETCh, which turns TLA+ specs into monitors that run beside production services. Each monitor applies the spec's allowed steps to live events. Their argument for checking steps rather than only invariants uses a lock server. An implementation can keep the invariant "no lock is held twice" and still do something the spec forbids, such as releasing a lock twice. Only a step-by-step check catches that.

To keep the monitors cheap, they relied on **refinement**: spec B refines spec A if every behavior B allows, A also allows. They monitor a broad spec in production and model-check a bounded one that refines it. FETCh found that a change made a year earlier had let conflicting data placements persist, fewer than 0.01% of them. They were harmless day to day, but two were enough to crash the system that recovers from placement data loss. No test exercised that failure.

A model that no longer describes the system will still pass.
