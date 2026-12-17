# Symbolic execution and bounded model checking

Berreta Futura · 2026-12-01 · GUIDE · Cristian Cadar, Daniel Dunbar, Dawson Engler

[Article](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [Inputs as unknowns](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/#section-inputs-as-unknowns)
- [Bounded model checking](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/#section-bounded-model-checking)
- [What it finds](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/#section-what-it-finds)
- [A green result is green about what?](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/#section-a-green-result-is-green-about-what)
- [Where it struggles](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/#section-where-it-struggles)
- [When to reach for it](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/#section-when-to-reach-for-it)
- [When an agent writes the code](https://berreta.franleplant.com/025/symbolic-execution-and-bounded-model-checking/#section-when-an-agent-writes-the-code)

A normal test runs code on one input and checks one answer. Symbolic execution runs it on an unknown. Each input becomes a variable, each branch splits the run in two, and at each risky operation a solver is asked whether any value could make it fail. If one can, you get that value as a ready-made test. Bounded model checking asks the same question about every execution up to a fixed size, such as ten loop iterations. Both find inputs that random testing would almost never guess. Neither proves anything beyond the paths, bounds and assertions it was given. KLEE did this for C and found bugs in some of the most heavily tested programs in Unix. Kani does it for Rust today.

## Inputs as unknowns

Take a function that receives an integer `x`. A test picks `x = 7` and runs. Symbolic execution leaves `x` as a symbol, a name meaning "any value this type allows", and carries it through the code as a formula. After `y = x + 1`, `y` is not a number. It is the expression `x + 1`.

At `if (y > 10)` the tool cannot know which way to go, so it goes both ways. It copies the run: one copy records `y > 10`, the other `y ≤ 10`. The facts a run has gathered so far form its **path condition**, the constraints an input must meet to drive the program down exactly that road. A program read this way is a branching map of every road it could take. Most of those roads have never been walked by any user.

At every dangerous operation (a division, a pointer dereference, an array index, an assertion), the tool asks a **constraint solver** whether some input satisfies the path condition and also triggers the failure. A constraint solver is a program that decides whether a set of logical conditions has a solution. A division by `x` becomes a hidden branch with the question "can `x` be zero here?" If the solver finds a solution, that solution is a **counterexample**: concrete input values that cause the bug. You can replay it on the ordinary compiled program, under an ordinary debugger.

The KLEE paper by Cadar, Dunbar and Engler (OSDI 2008) walks through MINIX's `tr`, a 169-line tool. KLEE started from symbolic command-line arguments and forked at a handful of branches. It reached a line where the code advanced a string pointer twice without checking for the terminating zero. It reported the input `tr [ "" ""`, which reads past the end of the string. In two minutes it generated 37 tests that covered every executable statement.

## Bounded model checking

A **model checker** explores every reachable state of a system and checks a property in each one. Real programs have too many states for that, so **bounded model checking** caps the search. Loops are unrolled a fixed number of times, inputs get a fixed size, and the bounded program becomes one large formula handed to a solver. The answer is either a counterexample or "no violation within this bound."

Kani, the open-source Rust verifier from AWS, uses **proof harnesses**. A harness looks like a unit test, except that its inputs come from `kani::any()`, which means "any value of this type." Below is a Rust version of an example from the KLEE paper, an optimised modulo checked against the plain one:

```rust
fn mod_opt(x: u32, y: u32) -> u32 {
    if y & y.wrapping_neg() == y {   // power of two?
        x & (y - 1)
    } else {
        x % y
    }
}

#[kani::proof]
fn mod_opt_matches_mod() {
    let x: u32 = kani::any();
    let y: u32 = kani::any();
    kani::assume(y != 0);
    assert_eq!(mod_opt(x, y), x % y);
}
```

This one harness covers every pair of 32-bit values at once. Delete the `assume` line and Kani reports `y = 0`. Zero passes the power-of-two test, so `y - 1` overflows. Kani's documentation says it checks panics, arithmetic overflow, many kinds of undefined behaviour, and your own assertions. Each run ends in one of three ways: the property is proved, it is disproved with a counterexample, or the tool runs out of resources. For code with loops, Kani lets you set the bound yourself with `#[kani::unwind(n)]`.

Comparing two implementations this way is called **equivalence checking**. KLEE used it at scale. It cross-checked 67 GNU Coreutils tools against their BusyBox counterparts and found, among other mismatches, that BusyBox's `comm` treated two different files as identical.

## What it finds

KLEE was run on all 89 stand-alone Coreutils programs, which its authors call "arguably the single most well-tested suite of open-source applications available." Its generated tests covered 90.9% of lines per tool on average (median 94.7%). The developers' own suite reached 68.4%. Overall, about one hour per tool exceeded the line coverage of a test suite built over fifteen years by 16.8%. Across 452 programs, KLEE found 56 serious bugs, ten of them in Coreutils. Three of those had existed since at least 1992.

One of them shows why random testing misses such bugs. In `pr`, a macro computes a tab width as `T - (pos % T)`. The code assumes `0 ≤ pos % T < T`, which holds only for non-negative `pos`. Backspaces can drive `pos` negative, so the width can reach `2T − 1` while the buffer holds `T` characters. KLEE produced the trigger: `pr -e` on a file of seven backspaces and a tab.

Random inputs rarely land on such a case. As the KLEE authors put it, "satisfying even a single 32-bit equality requires correctly guessing one value out of four billion," and a chain of such conditions is hopeless. In their comparison, giving random testing 44% more tests raised average coverage by only 1%.

The Rust results have the same character. In an AWS blog post, Rahul Kumar reports that Kani found five bugs in Firecracker's I/O rate limiter. The most significant was a rounding error that let guests exceed their bandwidth "by up to 0.01% in some cases." Kani also found a VirtIO bug where an untrusted guest could set up a queue overlapping a memory-mapped device region and crash Firecracker on boot. In hifitime, a time library with over 74 integration tests, Kani helped fix at least eight categories of bugs. Most sat near the zero, maximum and minimum durations.

## A green result is green about what?

A clean run covers less than it seems to. Read it against five limits:

- **Only the checks you wrote.** KLEE's authors note that their tool "only checks for low-level errors and violations of user-level asserts," while developer tests check that the output is right. If you never assert that the output is correct, a clean run says only that nothing crashed.
- **Only the paths explored.** Equivalence results "only hold on the finite set of paths that KLEE explores." Only if every path is exhausted does the result cover the whole function.
- **Only up to the bound.** "No violation with 10 loop iterations" says nothing about 11.
- **Only under your assumptions.** An `assume` that is too strict quietly removes the inputs that would have failed.
- **Only against the environment model.** KLEE replaces file and system calls with about 2,500 lines of hand-written models for roughly 40 system calls. The tool was designed to report no false positives, but its authors say that non-determinism and bugs in KLEE or its models "have produced false positives in practice."

## Where it struggles

**Path explosion.** Every branch can double the number of runs, and a loop whose exit depends on a symbolic value can fork without end. On Coreutils, KLEE peaked at 95,982 live runs at once, for `hostid`.

**Solver cost.** Before the authors' query optimisations, constraint solving took 92% of KLEE's running time.

**The heap and pointers.** When a pointer could refer to N different objects, KLEE copies the run N times. Memory objects must have concrete sizes. Of the 89 Coreutils tools, only `sort` needed a source edit: one large buffer had to shrink because it caused problems for the solver.

**Unsupported features.** KLEE does not handle symbolic floating point, threads or assembly. Kani's documentation lists concurrency among its unsupported features.

**Bounds are not proofs.** A bounded check is an exhaustive test of a small world. It gives no guarantee beyond that world.

## When to reach for it

Use it on small, critical units whose bugs live at the edges:

- parsers and input validation
- integer arithmetic near its limits
- bounds and overflow checks guarding a security boundary
- `unsafe` Rust
- an optimised function with a simple reference version to compare against
- encode/decode pairs, where `decode(encode(x)) == x` makes a ready-made assertion

Leave it out of whole-system tests, concurrent code, heavy floating point, and long loops over large data. If you already fuzz, Kani's integration with the Bolero framework lets the same harness run under both fuzzing and proof.

## When an agent writes the code

The Kani team tested ChatGPT by having it generate code, checking that code with Kani, and iterating between the two. They found that the generated code "does not always do what it is supposed to do," and that Kani caught bugs and corner cases it missed. Harnesses are cheap for an agent to write, so the agent can write them too.

Writing the harness is easy to delegate. Reading it is not. A harness is a claim about the code, and every part of it limits that claim. Before trusting a green result, ask four questions. Which inputs are `any()`? What is assumed? What is asserted? What is the bound? A proof covers what its harness covers and no more.

## Original sources

- [How Open Source Projects are Using Kani to Write Better Software in Rust](https://aws.amazon.com/blogs/opensource/how-open-source-projects-are-using-kani-to-write-better-software-in-rust/) · 2023-11-06
- [Getting started (The Kani Rust Verifier)](https://model-checking.github.io/kani/)
- [KLEE: Unassisted and Automatic Generation of High-Coverage Tests for Complex Systems Programs](https://www.usenix.org/legacy/event/osdi08/tech/full_papers/cadar/cadar.pdf)
