# Model checking with TLA+

Berreta Futura · 2026-12-01 · GUIDE · Hillel Wayne, Marc Brooker, Heidi Howard

[Article](https://berreta.franleplant.com/025/model-checking-with-tla/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [The bug that testing misses](https://berreta.franleplant.com/025/model-checking-with-tla/#section-the-bug-that-testing-misses)
- [States, steps, behaviors](https://berreta.franleplant.com/025/model-checking-with-tla/#section-states-steps-behaviors)
- [Reading a spec](https://berreta.franleplant.com/025/model-checking-with-tla/#section-reading-a-spec)
- [The model and its bounds](https://berreta.franleplant.com/025/model-checking-with-tla/#section-the-model-and-its-bounds)
- [What it catches](https://berreta.franleplant.com/025/model-checking-with-tla/#section-what-it-catches)
- [What it cannot see](https://berreta.franleplant.com/025/model-checking-with-tla/#section-what-it-cannot-see)
- [When to reach for it](https://berreta.franleplant.com/025/model-checking-with-tla/#section-when-to-reach-for-it)
- [Keeping the model honest](https://berreta.franleplant.com/025/model-checking-with-tla/#section-keeping-the-model-honest)

Model checking means testing a design before it becomes code. You describe a system as states and the steps allowed between them, and you state a rule that must always hold. A program called a model checker tries every possible ordering of those steps. It either confirms the rule survives all of them or returns the shortest sequence of steps that breaks it. TLA+ is the best-known language for this. It finds concurrency and protocol bugs that testing rarely reaches. It checks the model, not the code, and only within the bounds you set. Current practice therefore checks real execution logs against the model.

## The bug that testing misses

Hillel Wayne, who teaches TLA+, starts with a bank transfer:

```
if (from.balance >= amount)   # guard
  from.balance -= amount;     # withdraw
  to.balance += amount;       # deposit
```

This is correct while transfers run one at a time. Now let two run at once and interleave, so the steps of one can fall between the steps of the other. Alice has \$6 and sends Bob \$3 and \$4. The first guard passes. Before the first withdrawal, the second guard also sees \$6 and passes. Both withdraw, and Alice ends at −\$1.

Most orderings are harmless; a few are not. A test runs one ordering, so the bug survives. A fix is hard to trust for the same reason: if you add a lock and the bug stops appearing, you cannot tell whether you removed it or made it rarer.

## States, steps, behaviors

- A **state** is a snapshot of every variable.
- A **step** (TLA+ calls it an action) is an allowed move from one state to the next, such as "transfer X withdraws."
- A **behavior** is one possible run: a sequence of states.
- The **specification**, or spec, defines the starting states and the allowed steps, and therefore every behavior the system could have.
- An **invariant** is a condition that must be true in every state of every behavior, such as "no account goes negative."

TLC, the standard model checker for TLA+, builds every behavior the spec permits and tests each invariant. On a violation it returns an **error trace**, the exact sequence of states leading there. One failing behavior condemns the design, however many others pass.

## Reading a spec

Here is the core of Wayne's spec, written in PlusCal, a pseudocode-like notation that translates into TLA+:

```
variables acct \in [People -> Money];
define
  NoOverdrafts == \A p \in People: acct[p] >= 0
end define;

process wire \in 1..NumTransfers
variables amnt \in 1..5; from \in People; to \in People
begin
  Check:
    if acct[from] >= amnt then
      Withdraw: acct[from] := acct[from] - amnt;
      Deposit:  acct[to]   := acct[to] + amnt;
    end if;
end process;
```

- `acct \in [People -> Money]` means every assignment of balances to people. With two people and balances from 1 to 10, that is 100 starting states, and TLC explores from all of them.
- `NoOverdrafts` reads "for all people p, p's balance is at least zero."
- `process wire \in 1..NumTransfers` runs several transfers at once, each with any amount, sender, and receiver.
- `Check:`, `Withdraw:`, and `Deposit:` are **labels**. Everything under one label is a single uninterruptible step; between labels, another process may run. Putting the guard and the withdrawal under different labels is what lets the race appear.

Checked against `NoOverdrafts`, the spec fails. Nothing in it mentions databases or threads. It is a whiteboard design made precise enough to execute.

## The model and its bounds

The set of all reachable states, the **state space**, is usually infinite, since you could always add another account or transfer. So you check a **model**: the spec plus concrete limits, such as "three accounts, up to \$10 each, two transfers." Wayne found that one transfer passes and two fail.

A pass therefore means only this: no behavior of this design, within these limits, breaks these properties. Wayne says plainly that a pass does not guarantee the spec is correct, since an error may appear only at larger sizes. His empirical counterweight is that most errors appear at very small scopes: "if a system works with 3 workers, it'll probably also work with 25 workers."

## What it catches

Chris Newcombe and colleagues at Amazon Web Services report that by 2014 TLA+ had been used on ten large, complex systems and added significant value in every case. In DynamoDB's replication it found three bugs, some needing traces of 35 steps. One could lose data under a particular sequence of failures and recoveries. It had passed extensive design reviews, code reviews, and testing, and Tim Rath, who found it, is convinced that more of that work would not have caught it. In S3, Bogdan Munteanu specified an algorithm with a known bug. TLC found it in seconds, showed that the team's reviewed fix failed through a different trace, and verified a stronger one.

Not every gain was a bug count. With a checked spec, engineers dared to remove or narrow locks and weaken message-ordering rules. Writing a spec exposed ambiguities in design documents even when it found no bugs. Internally they pitched TLA+ as "exhaustively testable pseudo-code."

## What it cannot see

**It checks the model, not the code.** Amazon's most frequent question was how they know the code implements the verified design. Their answer: "we don't." Their defense is that a broken design almost guarantees broken code, and that a good invariant becomes good assertions in the code.

**It checks only what you can state.** Wayne notes that invariants look at one state and action properties at one step. A rule spanning several steps, such as "delete then undo restores the original," therefore needs workarounds. Real time and floating point are out of reach. Every property must hold for each behavior on its own. That excludes reachability ("this game is winnable") and rules that compare behaviors, which cover most security non-interference properties and percentile latency. Workarounds exist, but Wayne calls them hacks that make models messy.

**It takes effort to learn.** TLA+ needs logic and basic set theory. Even so, Amazon engineers from entry level to principal got useful results in two to three weeks. Agents now absorb part of that cost. In September 2026 Wayne noted that Boris Cherny, who created Claude Code, had mentioned Opus using TLA+ to find race conditions. Wayne welcomes this but rejects the claim that formal methods will solve agentic development once and for all. He sees pitfalls as well as potential in using TLA+ to check AI-written code.

## When to reach for it

Marc Brooker, one of the Amazon authors, reaches for TLA+, or increasingly the related language P, about every couple of months. He says it adds a lot of value when he does. His test is a tricky distributed protocol, a security boundary, or tangled business logic, where correctness matters to customers. Add any change that removes a lock or loosens an ordering rule, and any fix nobody fully trusts. It is the wrong tool for a CRUD form or a latency target.

When you ask an agent for a model check, ask it to state the invariants, the bounds, and which operations are atomic. Those are what a green result is green about.

## Keeping the model honest

A spec is written once; the code keeps changing.

**Trace validation.** Heidi Howard and colleagues on the Confidential Consortium Framework instrumented their 63,000-line C++ implementation to log internal state during existing tests. TLC then checked that each logged run was a behavior the spec allows. Combined with model checking and run in CI, this "smart casual verification" found six bugs in their consensus protocols. They note it lacks the guarantees of full formal verification.

**Runtime monitors.** At Datadog, Nicolas Couvrat's team built FETCh. It compiles TLA+ specs into Rust monitors that read production logs and report any event that matches no allowed step. Checking steps matters. Consider a lock server that asserts no lock is acquired twice but lets a lock be released twice: it keeps the invariant and still breaks the spec. On the Husky event database, the monitor found conflicting placement records that a change made about a year earlier had let persist. Fewer than 0.01% of placements conflicted, but two were enough to crash the backfill system during recovery from placement data loss. The team says tests cannot realistically exercise that scenario.

At design time a spec maps a territory that does not yet exist. Once the code exists, the territory moves, and the map stays as drawn unless someone holds it against the ground.

## Original sources

- [Conceptual Overview — Learn TLA+](https://learntla.com/intro/conceptual-overview.html)
- [Use of Formal Methods at Amazon Web Services](https://lamport.azurewebsites.net/tla/formal-methods-amazon.pdf)
- [Getting into formal specification, and getting my team into it too - Marc's Blog](https://brooker.co.za/blog/2022/07/29/getting-into-tla.html) · 2022-07-29
- [Reasoning about Distributed Protocols with Smart Casual Verification](https://decentralizedthoughts.github.io/2025-05-23-smart-casual-verification/) · 2025-05-23
- [How we continuously validate formal specifications in production](https://www.datadoghq.com/blog/engineering/continuous-formal-spec-validation/) · 2026-11-05
- [What TLA+ can and can't check](https://buttondown.com/hillelwayne/archive/what-tla-can-and-cant-check) · 2026-09-30
