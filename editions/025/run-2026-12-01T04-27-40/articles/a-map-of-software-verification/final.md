---
source_ids:
- systems-correctness-practices-at-amazon-web-serv-09a9df5b
- why-don-t-people-use-formal-methods-d412ca2b
- given-that-we-spend-little-effort-on-testing-how-252e5a57
- formal-methods-only-solve-half-my-problems-marc-b9fe996f
- formal-methods-education-at-brown-cs-717fecb6
- prediction-ai-will-make-formal-verification-go-m-5cb834ef
content_mode: map
label: MAP
---

Software verification asks one question: does the program do what it should? Every technique answers only part of it. A unit test covers the cases someone wrote. A property test covers the inputs a generator produced. A fuzzer covers the inputs it found in the time it ran. A simulation covers the seeds and faults it tried. A model checker covers every state of a small model. A proof covers every input, under its assumptions. The techniques differ in four ways: how much they cover, what they examine, what they cost, and when they run. Real teams combine them and save the costly ones for the places where a bug would hurt most. AI agents now write code faster than people can check it. They also make the costly checks cheaper to build. That leaves the human with the work no tool does: deciding what must be true, and asking of every passing result what it actually covered.

## What verification is

A *specification* says what software must do. An *implementation* is the code that runs. *Verification* is the work of showing that the implementation meets the specification.

Testing and proving are usually treated as opposites. They are two ends of one scale. Both ask the same question: what did this check cover? A test covers the cases you ran. A proof covers every input, but only under the assumptions it states and only for the property it was asked about. Dijkstra put the limit of testing this way: "Program testing can be used to show the presence of bugs, but never to show their absence." Proofs have a limit as well. They can show that bugs are absent only relative to a statement that a person wrote, and that statement can be wrong.

So a passing result, the green tick in a CI run, speaks only for what was checked: these inputs, this model, this bound, these assumptions. The question to ask of any green result is what it is green about.

Every technique beyond plain examples needs the same thing: a statement of correctness more general than one expected output. Depending on the field it is called a *property*, an *invariant*, a *specification* or an *oracle*, but it is always a rule that decides whether a result is right. Here is one, written as a property-based test in Python:

```python
@given(lists(integers()))
def test_sorting_twice_changes_nothing(xs):
    assert sorted(sorted(xs)) == sorted(xs)
```

The test generates many lists and checks the rule on each. It is also weak. A "sort" that always returned an empty list would pass. Learning to state rules precisely, and to notice when they say too little, is the skill that carries from one technique to the next.

## Four ways the techniques differ

**Reach.** How much of the space of inputs or states a green result covers. Picture every input a program could receive as a library too large to walk through. Examples take a few books off the shelves. Generated inputs take thousands. Simulations and fault injection walk through messy histories, with crashes and reordered messages. Model checking visits every room of a small model of the library. A proof speaks for every shelf at once.

**Target.** What is examined. Some techniques check the code itself. Others check a *model*, a simplified description of the design that is cheaper to explore but can drift away from the code as the code changes. A third group checks the running code against the model.

**Cost.** What it takes to write the check, to run it, and to keep it true as the code changes. Where this issue places a technique on that scale is an editorial judgment. Nobody has measured it.

**Timing.** Tests, fuzzers, checkers and provers run at build time, before the code ships. Contracts, monitors and checks on production logs run at run time, against real executions.

## The family tree

**Examples.** Unit, integration and end-to-end tests check chosen cases at different sizes. Contract tests check the agreement between a service and its callers. Snapshot tests compare output with a saved copy. The article on unit, integration and end-to-end tests covers these, and the article on mutation testing measures how good such tests are by planting small bugs and seeing whether any test notices.

**Many inputs.** Property-based testing generates inputs and checks a stated rule against each one. Fuzzing feeds a program huge numbers of mutated inputs and watches for crashes and failed checks. *Differential testing* uses an old system as the specification: the new one must behave the same way. It appears in the articles on fuzzing and on verifying AI-written code.

**Behaviour over sequences.** Model-based testing describes a feature as a small state machine and generates tests from its paths. It is covered in the article on model-based testing and state machines.

**Messy runs.** Deterministic simulation testing runs a whole distributed system on one thread with a fake clock, network and disk, so that any failure can be replayed exactly. Fault injection, chaos engineering and Jepsen break real running systems on purpose and check what survives. Each has its own article.

**Cheap proofs and runtime watching.** Types rule out whole classes of bad values before the program runs. Contracts state what a function requires and promises. Runtime verification watches executions for broken rules. All three are in the article on types, contracts and runtime checks.

**Solver-driven.** Symbolic execution treats inputs as unknowns and asks a solver whether any value breaks an assertion. Bounded model checking does the same up to a size limit. See the article on symbolic execution and bounded model checking.

**Design level.** Model checking explores every state of a design model written in a language such as TLA+, P or Alloy. Here is a small TLA+ module:

```
---- MODULE Account ----
EXTENDS Naturals
VARIABLE balance
Init == balance = 10
Next == \/ (balance >= 3 /\ balance' = balance - 3)
        \/ (balance < 10 /\ balance' = balance + 1)
NoOverdraft == balance >= 0
====
```

`balance'` is the value in the next state, `\/` means "or", and `/\` means "and". The account can withdraw 3 if it holds at least 3, or deposit 1 up to a cap of 10. A model checker such as TLC visits every reachable balance and reports any state in which `NoOverdraft` is false. With one actor, the guard keeps the account safe. The article on model checking with TLA+ shows two concurrent transfers overdrawing an account that a guard like this was meant to protect.

**Proofs.** *Auto-active verifiers* such as Dafny and Verus check annotated code with an automatic solver. *Proof assistants* such as Lean, Coq (now Rocq) and Isabelle check proofs that are built step by step. These are covered in the articles on proof assistants and on trusting machine-checked proofs written by AI.

## How they relate and compose

Moving down that list buys reach and costs effort and expertise. The trade is not one-way, because each step changes what can go wrong.

Models drift from code. In their 2014 paper, AWS engineers were asked how they know their code implements the design they verified. They answered "we don't." Several techniques now bridge that gap. Model-based testing drives the real application through a model's paths. Trace validation, used by Microsoft's CCF team, checks logged runs against a TLA+ specification. Runtime monitors, such as Datadog's FETCh and AWS's PObserve, check production behaviour against a formal specification.

A proof does not remove risk. It moves it from the code to the specification and its assumptions. A Dafny method that promises only a non-negative result verifies even if it returns zero every time.

Teams combine techniques. AWS's recent survey in *Communications of the ACM*, by Marc Brooker and Ankush Desai, describes the full set in use:

- P models for S3's move to strong consistency.
- Property-based testing on S3's ShardStore.
- Deterministic simulation and fault injection.
- Fuzzing of SQL on Aurora.
- Kani proofs on Firecracker.
- Dafny proofs for the Cedar authorization language.

The authors name formal specifications used as test oracles as perhaps the most important part. The pattern is a common one. Types and unit tests go everywhere. Property tests and fuzzing go on parsers and data structures. Simulation goes on distributed protocols. Model checking goes on the hardest designs. Proofs go where a bug would be catastrophic.

Some questions fall outside all of these. Brooker has written that formal methods address safety and liveness, while questions of latency, cost and behaviour under overload need simulation and prototypes. The AWS engineers knew of no feasible way to model a slowdown that feeds on its own retries.

## Why now

Agents generate code far faster than anyone can review it. Checking, not writing, now sets the pace. Addy Osmani, describing the Claude Code team, says that without automated verification you can run one or two agents at a time, and with it, dozens or hundreds.

Agents also cut the cost of the expensive parts. Google's OSS-Fuzz team reported 26 new vulnerabilities found with fuzz harnesses written by language models, one of them in OpenSSL. Anthropic and Theorem produced about 180 million lines of Rocq proofs, of which "virtually none" needs manual review, because a checker confirms every step. Martin Kleppmann predicts that AI will bring formal verification into the mainstream. His reasoning is that a hallucinated proof does no harm when the checker rejects it.

The checker cannot say whether the statement it confirmed is the one you meant. A 2025 benchmark of AI-written verified code found that roughly 9% of successful runs rested on specifications that were too weak. One model satisfied a sorting specification by returning an empty list. The human's job therefore moves upward, from reading code to deciding what must be true and judging whether a stated specification says it. The article on verifying AI-written code shows teams doing this in practice.

## How to choose

Start from the cost of a bug, not from the tool. Find where failures would hurt and where ordinary tests rarely reach: concurrency, retries, state machines, parsers of untrusted input, money, permissions. A 2014 study by Yuan and colleagues found that 92% of catastrophic failures in the distributed systems they tested came from incorrect handling of non-fatal errors. That is code the happy path never runs.

Then pick the cheapest technique whose green result covers that risk. Make every check able to fail. Plant a bug and confirm the check catches it, and do not let the code under test edit the check that judges it. When the run is green, write down what it covered and what it did not.
