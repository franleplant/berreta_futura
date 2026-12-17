# A map of software verification

Berreta Futura · 2026-12-01 · MAP · Marc Brooker, Hillel Wayne, Martin Kleppmann

[Article](https://berreta.franleplant.com/025/a-map-of-software-verification/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [What verification is](https://berreta.franleplant.com/025/a-map-of-software-verification/#section-what-verification-is)
- [Four ways techniques differ](https://berreta.franleplant.com/025/a-map-of-software-verification/#section-four-ways-techniques-differ)
- [The families](https://berreta.franleplant.com/025/a-map-of-software-verification/#section-the-families)
- [How they fit together](https://berreta.franleplant.com/025/a-map-of-software-verification/#section-how-they-fit-together)
- [Why now](https://berreta.franleplant.com/025/a-map-of-software-verification/#section-why-now)
- [How to choose](https://berreta.franleplant.com/025/a-map-of-software-verification/#section-how-to-choose)

Verification means checking that software does what it should. Every technique, from a single unit test to a machine-checked proof, compares behaviour with some statement of what is correct, over some range of cases. The techniques differ in four ways: how wide that range is, whether they check the code or a model of it, what they cost, and whether they run before release or in production. None covers everything, so every passing result raises the same question: green about what? Agents now write code faster than people can read it. They can also write the checks, including properties, models and proofs that were once specialist work. What remains for people is deciding what must be true. This issue walks the territory from cheap, narrow checks to costly, wide ones, and ends with what changes when agents write the code.

## What verification is

A **specification** says what software must do. An **implementation** is what it actually does. **Verification** checks the second against the first.

A test runs chosen inputs and compares the outputs with expected ones. A proof shows that every input gives a correct result, under stated assumptions. Between the two lie techniques that try thousands of inputs, millions of event orderings, or every state of a simplified model. Each passing result speaks only for what it checked: these inputs, this model, this bound, these assumptions. Dijkstra put the limit of testing in one line: it "can be used very effectively to show the presence of bugs but never to show their absence."

Every technique beyond plain examples needs something more general than one expected output:

- A **property** is a rule that should hold for every input.
- An **invariant** is a condition that should hold in every state.
- An **oracle** is any means of telling a right answer from a wrong one.

Here is a property, written for the Python library Hypothesis:

```python
@given(lists(integers()))
def test_sorting_twice_equals_once(xs):
    assert my_sort(my_sort(xs)) == my_sort(xs)
```

The rule is weak. A `my_sort` that returns its input unchanged passes, because nothing here says the output is in order. As the article on property-based testing puts it, a property is only as strong as the wrong programs it rules out.

A specification of a design looks similar. This TLA+ module describes two processes sharing a critical section, a stretch of code only one may run at a time:

```tla
---- MODULE Mutex ----
VARIABLE crit
Init == crit = {}
Next == \E p \in {1, 2} : \/ crit = {} /\ crit' = {p}
                          \/ crit = {p} /\ crit' = {}
Safe == crit \in {{}, {1}, {2}}
====
```

- `crit` is the set of processes inside the section.
- `Init` is the starting state.
- `Next` lists the allowed steps: enter when the section is empty, or leave.
- `Safe` is the invariant: at most one process is inside.

A model checker visits every reachable state and tests `Safe` in each. Drop the guard `crit = {}` and write `crit' = crit \union {p}`. The checker then returns the trace `{}`, `{1}`, `{1, 2}`.

Saying precisely what correct means is the skill that carries from one technique to the next.

## Four ways techniques differ

**Reach** is how much of the possible behaviour a passing result covers. In rising order: chosen examples; many generated inputs; messy executions with injected faults and reordered events; every state of a model within set bounds; every input.

**Target** is what gets checked. Some techniques check the code itself. Some check a model of the design, which is cheaper to explore but can drift from the code as the code changes. Some check the code against the model.

**Cost** covers writing the check, running it, and keeping it true as the code changes.

**Timing** is when the check runs. Tests, fuzzers, model checkers and provers run at build time, before anything ships. Contracts, monitors and checks of production logs run at run time. They see real traffic, but only the traffic that actually happened.

## The families

- **Examples.** Unit, integration, end-to-end and contract tests check cases someone chose. Snapshot tests, which compare output with a saved earlier copy, belong here too. See "Unit, integration and end-to-end tests". "Mutation testing" checks the tests themselves: it plants small bugs and counts how many the suite notices.
- **Many inputs.** "Property-based testing" states rules and generates inputs to break them. "Fuzzing" mutates inputs, guided by which code they reach, and watches for crashes. Differential testing uses an old system as the specification: run old and new on the same input and examine every difference. "Verification for AI-written code" shows it at scale.
- **Sequences of events.** "Model-based testing and state machines" generates tests from a model of the states a feature can be in, then runs them against the real app.
- **Messy runs.** "Deterministic simulation testing" runs a distributed system in one thread with faked time, network and disk, so any failure replays from a seed. "Fault injection, chaos engineering and Jepsen" breaks real systems on purpose and checks what survives.
- **Cheap proofs and runtime watching.** "Types, contracts and runtime checks" covers compile-time guarantees for every input, assertions on entry and exit, and monitors that judge live runs.
- **Solver-driven search.** "Symbolic execution and bounded model checking" treats inputs as unknowns and asks a solver whether any value can cause a failure, up to a set bound.
- **Design level.** "Model checking with TLA+" explores every state of a design before code exists. P, used widely at AWS, and Alloy work in the same territory.
- **Proofs.** "Proof assistants and verified programs" covers verifiers such as Dafny and Verus and proof assistants such as Lean, Rocq and Isabelle. "Trusting machine-checked proofs when AI writes them" covers what a checked proof does and does not establish.

## How they fit together

Moving outward on the map buys reach and costs effort and expertise. Models and code drift apart, so several techniques exist to bridge them:

- **Model-based testing** generates tests from the model and runs them against the real app.
- **Trace checking** compares logs from real runs with the specification.
- **Runtime monitors** compiled from a specification watch production.

A proof moves risk out of the code and into the specification and its assumptions. In a September 2025 benchmark, a model asked to sort a list and remove duplicates returned the empty list and proved it correct. The proof was valid and the specification was wrong.

Teams that take correctness seriously stack techniques. Marc Brooker and Ankush Desai describe AWS doing exactly this:

| Technique | Where AWS used it |
| --- | --- |
| P models | Moving S3 to strong consistency |
| Property-based testing | S3's ShardStore |
| Fuzzing, compared against a non-sharded engine | Aurora's sharding |
| Dafny proofs, then differential testing of the Rust code against them | The Cedar policy language |
| Kani | Firecracker's virtualization boundary |

Their summary is that formal specifications serve as "test oracles that provide the correct answers for many of AWS's testing practices."

A reasonable default follows from this. Use types and unit tests everywhere. Add property tests and fuzzing on parsers and data structures, simulation on distributed protocols, model checking on the hardest designs, and proofs where a bug would be catastrophic.

## Why now

Lauren, an engineer at Cursor, argues that verification is now the slowest step in building software with agents. Without a way to trust each result, running agents in loops "just creates compounding slop and more work for humans."

Agents also make the expensive parts cheaper. Datadog observes that agents can now write TLA+ specifications and simulation harnesses, turning former multi-month efforts into pipeline stages. Martin Kleppmann predicted in 2025 that this would bring formal verification into the mainstream. His reasoning: when an AI writes a proof, hallucination matters little, because the checker rejects any invalid proof.

The checker cannot tell whether the statement says what was meant. An agent that derives tests or properties from the code may copy the code's mistakes into them. The human job moves from writing checks to deciding what must be true and judging whether the stated specification is the right one.

## How to choose

Start from the cost of a bug, not from the tool. Find where failures would hurt and where ordinary tests rarely reach: concurrency, retries, state machines, parsers, money, permissions.

Pick the cheapest technique whose passing result actually covers that risk. Make every check able to fail: plant a bug and confirm the check catches it. When a result comes back green, write down what it covered and what it did not. Then decide whether that is enough to ship.

## Original sources

- [Systems Correctness Practices at Amazon Web Services](https://cacm.acm.org/practice/systems-correctness-practices-at-amazon-web-services/) · 2025-05-29
- [Why Don't People Use Formal Methods?](https://www.hillelwayne.com/post/why-dont-people-use-formal-methods/) · 2019-01-21
- [Given that we spend little effort on testing, how should we test software?](https://danluu.com/testing/)
- [Formal Methods Only Solve Half My Problems - Marc's Blog](https://brooker.co.za/blog/2022/06/02/formal.html) · 2022-06-02
- [Formal Methods Education at Brown CS](https://blog.brownplt.org/2026/11/25/fm-edu.html) · 2026-11-25
- [Prediction: AI will make formal verification go mainstream — Martin Kleppmann’s blog](https://martin.kleppmann.com/2025/12/08/ai-formal-verification.html) · 2025-12-08
