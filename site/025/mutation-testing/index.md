# Mutation testing

Berreta Futura · 2026-12-01 · GUIDE · Goran Petrović, Mark Harman

[Article](https://berreta.franleplant.com/025/mutation-testing/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [What it is](https://berreta.franleplant.com/025/mutation-testing/#section-what-it-is)
- [A tiny example](https://berreta.franleplant.com/025/mutation-testing/#section-a-tiny-example)
- [Why coverage is not enough](https://berreta.franleplant.com/025/mutation-testing/#section-why-coverage-is-not-enough)
- [How it works in practice](https://berreta.franleplant.com/025/mutation-testing/#section-how-it-works-in-practice)
- [What goes wrong](https://berreta.franleplant.com/025/mutation-testing/#section-what-goes-wrong)
- [How Google made it usable](https://berreta.franleplant.com/025/mutation-testing/#section-how-google-made-it-usable)
- [Mutants from a language model](https://berreta.franleplant.com/025/mutation-testing/#section-mutants-from-a-language-model)
- [Why it matters more with AI agents](https://berreta.franleplant.com/025/mutation-testing/#section-why-it-matters-more-with-ai-agents)
- [When to reach for it](https://berreta.franleplant.com/025/mutation-testing/#section-when-to-reach-for-it)
- [Green about what](https://berreta.franleplant.com/025/mutation-testing/#section-green-about-what)

Mutation testing checks your tests, not your code. A tool makes many copies of your program, each with one small deliberate bug: a `>` turned into `>=`, a line deleted, a `+` turned into `-`. It runs your test suite against each copy. If the tests fail, the bug was caught. If they pass, your suite would have let that bug ship. The share of bugs caught is a more honest measure of test strength than line coverage. The costs are compute time and a steady supply of bugs that turn out to change nothing. Now that AI agents write tests as readily as code, it is one of the few cheap ways to check the checker.

## What it is

A **mutant** is a copy of your program with one small change. A **mutation operator** is the rule that makes the change, such as "swap a relational operator" or "delete a statement." You run your tests against each mutant:

- If a test fails, the mutant is **killed**. Your suite noticed.
- If every test passes, the mutant **survived** (PIT says it **lived**). Your suite did not notice.

The **mutation score** is the fraction of mutants killed. PIT, the standard tool for Java, puts the whole idea in one line: if your tests fail, the mutation is killed; if they pass, it lived; the percentage killed gauges the quality of your tests.

The question it answers is narrow and useful: *would my suite notice a real bug here?*

## A tiny example

```python
def can_vote(age):
    return age >= 18

def test_can_vote():
    assert can_vote(30)
    assert not can_vote(5)
```

Every line is covered. Now mutate `>=` to `>`. The mutant still says yes to 30 and no to 5, so it survives. The survivor tells you exactly what to write: a test for `can_vote(18)`. Your tests were never asking about the boundary, which is where this kind of bug lives.

## Why coverage is not enough

**Line coverage** measures which lines your tests *executed*. It does not measure whether the tests *checked* anything those lines did. PIT puts it bluntly: coverage can only identify code that is definitely not tested.

Google's mutation-testing paper (Petrović, Ivanković, Fraser and Just, 2021) gives a fully covered function that is still weakly tested:

```java
public Buffer view() {
  Buffer buf = new Buffer();
  buf.Append(this.internal_buf); // mutation: delete this line
  return buf;
}
```

The tests call `view()` but never look at what is in the returned buffer. Coverage reports the `Append` line as tested. Deleting it changes nothing the tests see, so the mutant survives and the gap becomes visible.

Coverage tells you where your tests went; mutation tells you whether they were looking.

## How it works in practice

The common operators are small and mechanical. Google uses five:

| Operator | Example change |
|---|---|
| Arithmetic (AOR) | `a + b` → `a - b` |
| Logical connector (LCR) | `a && b` → `a \|\| b` |
| Relational (ROR) | `a > b` → `a >= b` |
| Unary insertion (UOI) | `a` → `a++`, `b` → `!b` |
| Statement block removal (SBR) | delete the statement |

The tool generates mutants, compiles them, runs the relevant tests against each, and reports survivors line by line. PIT's report shades each line twice: once for line coverage, once for mutation coverage.

## What goes wrong

**It is expensive.** Each mutant means another test run, and a program has a vast number of possible mutants. The Google authors write that mutation testing "has long been considered intractable" for this reason. On 5,000 sampled changes, generating every mutant produced a median of 820 per change. PIT says it can analyse in minutes what earlier systems took days to do, but the cost scales with your code and your tests.

**Equivalent mutants.** An **equivalent mutant** changes the code without changing its behaviour, so no test can kill it. Removing a cache lookup only makes the program slower. In Java, `size() == 0` → `size() <= 0` is the same check, since size is never negative. The Google paper calls equivalent mutants "a plague" that "cannot generally be detected automatically." Each one costs a person minutes to recognise.

**Unproductive mutants.** Worse in practice are mutants that *can* be killed but should not be. Changing `new ArrayList(64)` to `new ArrayList(16)` is detectable if you assert on capacity, but such a test checks the implementation rather than the behaviour and breaks for no good reason. Google counts a mutant **unproductive** if it is equivalent or if a test for it would not improve the suite. When Google first showed mutants to its developers, they classified 85% as unproductive.

There is a quiet strangeness here. Around every program stands a large set of near-twins, each one character away. Most differ in ways that matter, some in ways that nobody would care about, and some not at all. The tool cannot tell these apart. Only a reader can.

## How Google made it usable

Google's codebase is about two billion lines, with more than 500 million test runs a day. Mutating everything was out of the question. Three ideas made it work:

1. **Mutate only what changed.** Mutants are generated only for covered lines in a **changelist** (Google's word for a change under code review) and shown as review comments.
2. **Skip arid code.** An **arid node** is code where mutants are nearly always unproductive: logging, timeouts and deadlines, flags, memory reservation, monitoring counters. Google has more than a hundred such rules, grown from developer feedback. When the authors sampled 100 nodes suppressed by the logging rule, 99 were correctly suppressed.
3. **One mutant per line, chosen by history.** The operator is picked based on how similar code fared before, both in survival and in whether reviewers clicked "Please fix" or "Not useful."

The median fell from 820 mutants per change to 7. Reported mutants are capped at seven per file in the change. The productive share rose from 15% to 89%. Choosing operators by context raised the chance a mutant survived by more than 40% and the chance a reviewer wanted it fixed by almost 50%, compared with random choice.

The lesson is not about scale. Mutation testing becomes useful when it shows a person a few mutants worth acting on, at the moment they are already looking at the code.

## Mutants from a language model

Rule-based operators produce mutants that are often unrealistic, and a person still has to write the test that kills each survivor. Meta's Automated Compliance Hardening tool (ACH), described by Foster, Harman and colleagues in February 2025, uses LLMs for both halves:

1. An engineer describes, in plain text, the kind of bug they fear, for example a privacy leak.
2. ACH generates mutants that fit that description and filters out likely equivalents.
3. ACH generates tests and keeps only those shown to kill the mutants.

Meta says the description "can be incomplete, and even self-contradictory," and ACH still produces tests it proves will catch bugs of that kind. Meta has applied it to Facebook Feed, Instagram, Messenger and WhatsApp, and claims this is the first time LLM-based mutant and test generation have been combined and deployed in large industrial systems. The shift is from targeting uncovered code to targeting a named class of fault.

## Why it matters more with AI agents

When an agent writes both the code and the tests, a green test run tells you the agent agrees with itself. It does not tell you the tests would notice a mistake. A test with weak assertions passes as happily as a good one. Mutation score is a direct, mechanical check on that: plant bugs, see whether the agent's tests catch them. Ask the agent to run mutation testing on the code it just changed, then read the survivors. Each one is either a missing test, an equivalent mutant, or a line nobody should test. Deciding which is the human part of the job.

## When to reach for it

- **You trust your coverage number and should not.** Run it once on a well-covered module and read the survivors.
- **On changed code, often.** PIT and Google agree: mutate the diff, not the codebase.
- **On code where a wrong boundary or a dropped line is costly:** money, permissions, privacy, parsing.
- **After an agent writes tests.** It is the cheapest independent check you have.

Skip it on glue code, logging, configuration and anything time-dependent, or configure the tool to ignore them.

## Green about what

A high mutation score means your tests notice the kinds of change your operators make, on the lines you mutated. It does not mean the code is correct; the tests may faithfully enforce the wrong behaviour. It does not mean the tests check the specification rather than the implementation. It says nothing about bugs no operator would produce, such as a missing feature or a wrong requirement. A surviving mutant is a question, not a verdict: it may be a gap, or it may be a twin that differs from the original in nothing that matters.

## Original sources

- [Revolutionizing software testing: Introducing LLM-powered bug catchers](https://engineering.fb.com/2025/02/05/security/revolutionizing-software-testing-llm-powered-bug-catchers-meta-ach/) · 2025-02-05
- [PIT Mutation Testing](https://pitest.org/)
- [Practical Mutation Testing at Scale](https://arxiv.org/pdf/2102.11378)
