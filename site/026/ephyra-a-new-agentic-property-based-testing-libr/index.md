# Ephyra: A new agentic property-based testing library to find the bugs you missed

Berreta Futura · 2026-11-30 · ARTICLE · Alp Keles

[Article](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [The problem](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/#section-the-problem)
- [Property-based testing](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/#section-property-based-testing)
- [How the generator grows](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/#section-how-the-generator-grows)
- [Some of the bugs](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/#section-some-of-the-bugs)
- [Trying it](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/#section-trying-it)
- [What we do not yet know](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/#section-what-we-do-not-yet-know)

A 24-year-old memory-safety bug in OCaml, a 21-year-old exponential parsing bug in PostgreSQL, and a 13-year-old database corruption in SQLite had all survived years of testing. Coding agents helped us find them by writing and improving test case generators with [Ephyra](https://github.com/datadog-labs/ephyra), our open source library for agentic property-based testing. Across 26 well-tested open source systems, we reported 535 previously unknown bugs upstream. Maintainers have confirmed 373 so far and fixed 313. Ephyra is experimental and is not a supported Datadog product. Our [paper](https://arxiv.org/abs/2611.23282) will appear at the Future of Property-Based Testing workshop at POPL 27 in January.

## The problem

Coding agents are increasingly better at writing software. Verifying that it behaves correctly is still difficult. Code review can miss subtle interactions, and traditional testing is overwhelmed by the volume of AI-written code.

## Property-based testing

A property is a rule that must hold for any input or state. Sorting a list, for example, should order the elements and keep every one, duplicates included. A generator produces random inputs, and Ephyra checks the rule against each. When one fails, Ephyra shrinks it to a small example that still breaks the rule, such as `[7, 7]`.

Building good generators has traditionally taken significant time and expertise. In Ephyra, engineers define the properties, and agents write and improve the generators using feedback from test runs.

Properties range from "never produce a memory violation" to domain-specific rules such as Ternary Logic Partitioning (TLP), which rests on SQL's three-valued logic: every predicate is `TRUE`, `FALSE`, or `NULL`. We used TLP on SQLite, Turso, PostgreSQL, DataFusion, and DuckDB. In one SQLite case, three partitioned queries totaled 2, while `sum(b ORDER BY a)` returned 1.

## How the generator grows

For SQLite, we first asked the agent to generate valid database files. We then guided it toward new properties and new parts of SQLite. Each feature added becomes part of the generator's vocabulary and can expose bugs in that feature or in its interactions with features already under test.

As the agent hill-climbs code coverage, the engineer can stay entirely outside the loop. The agent can then choose new regions to cover, and triage, deduplicate, locate, and perhaps even fix the bugs it finds.

## Some of the bugs

The bugs we found range in age from one day to 24 years.

- **SQLite:** Three `DELETE` statements made SQLite report its own database as malformed. The bug was nearly 13 years old and was our first Ephyra report.
- **OCaml:** A non-exhaustive `match` jumped through a wild pointer instead of raising `Match_failure`, a memory-safety failure in plain, safe OCaml. The bug was 24 years old.
- **PostgreSQL:** A 670-byte query needed nearly 100 GB of memory to parse. PostgreSQL rewrites `a BETWEEN b AND c` by copying `a`, so the work doubles with each level of nesting. At 26 levels, the query could not be canceled. The bug was at least 21 years old.
- **Lean 4:** Lean treated `5` and `5.0` as different patterns when matching floats. The compiled program and the proof checker gave the same wrong answer, so `decide` proved that `f 5.0 1 = 2` is false when 2 was expected. The bug was four months old, and Lean fixed it the day after our report.
- **DuckDB:** A query with `LIMIT 1` returned three rows in version 2.0.0. The bug was 15 days old.

## Trying it

Ephyra is written in Rust but can test software in many languages, including C++ and Python. The repository includes the library, case studies, a CLI, and a Datadog integration. The [startup guide](https://github.com/datadog-labs/ephyra/blob/main/STARTUP.md) explains how to use it with a coding agent. To begin, give your agent this prompt:

```text
Let's test <my library> with ephyra
(https://github.com/datadog-labs/ephyra). Read its README and
STARTUP.md first, then autonomously start writing and optimizing
Ephyra tests until we find any bugs; validate, triage, and notify me.
```

## What we do not yet know

Our work provides evidence that autonomous generator optimization is an effective testing strategy. It does not yet validate Ephyra's design choices or establish its place in the broader agentic testing landscape. We also personally validated and submitted every bug report. We plan to investigate three areas:

- **Controlled experiments:** to measure reliability, cost, and generality, which finding bugs in well-tested systems leaves unanswered.
- **A standalone Ephyra Agent:** to determine what autonomous reports should contain so more teams can use Ephyra without an added maintenance burden.
- **Optimizing Ephyra itself:** our experiments so far used a classical property-based testing loop and should be reproducible in any library that supports handwritten generators and shrinkers. Ephyra's distinct design will matter more when agents optimize the whole loop, for example by implementing swarm testing or tuning the power scheduler.

Figure · [Ephyra workflow from an engineer-defined property to agent-optimized testing and reported bugs.](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/#figure-figure-1)

## Original sources

- [Ephyra: A new agentic property-based testing library to find the bugs you missed](https://www.datadoghq.com/blog/ai/agentic-property-based-testing-with-ephyra/) · 2026-11-24
