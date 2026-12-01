---
source_ids:
- how-open-source-projects-are-using-kani-to-write-256c6476
- getting-started-the-kani-rust-verifier-1c8f1ce8
- klee-unassisted-and-automatic-generation-of-high-348862ea
content_mode: guide
label: GUIDE
---

Most tests ask whether one input works. Symbolic execution asks whether *any* input can break an assertion. It runs the program with its inputs left as unknowns, records the condition behind each branch, and hands those conditions to a solver, a program that either finds values satisfying a set of constraints or shows that none exist. When the solver finds a breaking value, you get a concrete input you can rerun in an ordinary debugger. Bounded model checking applies the same idea up to a size limit: loops run at most N times, buffers hold at most N items. Inside the limit, a pass means no input fails. Outside it, the check says nothing. The price is that paths multiply fast, and loops, pointers and the outside world make them multiply faster.

## From one value to all of them

A unit test fixes `x = 5` and checks the answer. Symbolic execution leaves `x` as a *symbolic value*, a name that stands for every value `x` could take. Operations build expressions instead of numbers: `y = x + 1` stores `x + 1`, not 6.

When the code branches on a symbolic value, the tool asks the solver which sides are possible. If both are, it follows both, and each copy of the run remembers the condition that sent it there. That record is the *path condition*. After `if (x > 10)`, one copy carries `x > 10` and the other `x ≤ 10`. Each later branch splits the copies again, until the single run has become a tree holding every road the program could take.

At each dangerous operation, such as a pointer dereference, a division or an assertion, the tool asks a second question: does any value allowed by this path condition make the operation fail? If so, the solver names one. That value is a test case.

KLEE, a symbolic execution tool for C described by Cadar, Dunbar and Engler in 2008, works this way. In a two-minute run on the 169-line `tr` utility from MINIX, it generated 37 tests covering every executable statement and found a buffer overflow. On one branch the code advances a pointer twice without checking whether the string has ended. The input `tr [ "" ""` walks it past the terminating zero into invalid memory.

## Why the counterexample matters

The output is an input, not a warning. KLEE's test cases run against the unmodified program compiled with gcc, so a developer can watch the bug happen in gdb. The COREUTILS bugs KLEE reported were confirmed and fixed within two days, and versions of its tests entered the official regression suite.

Random testing rarely gets there. As the KLEE authors put it, satisfying even a single 32-bit equality means guessing one value out of four billion, and getting a sequence of such conditions right is hopeless.

One bug in `pr`, the GNU pagination tool, shows the kind of thing a solver finds and a reader misses. The code assumed that `x mod y` always lies between 0 and `y`. That holds only for positive numbers. Backspaces in the input could drive a position counter negative, so a computed width could reach almost twice the size of the buffer it was written into. The bug had been there since at least 1992.

## Proving, not only finding

KLEE's constraints are exact down to the bit. If the solver says the failing side of an assertion cannot run on a given path, then no input on that path can violate it, modulo bugs in KLEE or non-determinism in the code. That turns the tool into a checker of equivalence:

```c
unsigned mod_opt(unsigned x, unsigned y) {
  if ((y & -y) == y)          // power of two?
    return x & (y - 1);
  else
    return x % y;
}
unsigned mod(unsigned x, unsigned y) { return x % y; }

int main() {
  unsigned x, y;
  make_symbolic(&x, sizeof(x));
  make_symbolic(&y, sizeof(y));
  assert(mod(x, y) == mod_opt(x, y));
}
```

Two paths reach the assertion, one per side of the power-of-two test. The solver shows that neither can fail. Along the way KLEE also reports the division by zero when `y = 0`. The result: the two functions agree for every non-zero `y`, established with a few lines of C.

The guarantee covers only the paths KLEE explored. If it exhausts all of them, the equivalence is total. If time runs out first, the unexplored paths remain unknown, exactly as with ordinary tests. The same trick works for an optimized function against a reference version, a patch against the original, or an inverse pair such as `uncompress(compress(x)) == x`. KLEE's authors crosschecked 67 COREUTILS tools against their BUSYBOX equivalents this way and found, among other mismatches, a BUSYBOX `comm` that treated two different files as identical.

## Bounded model checking, in Rust

*Model checking* means examining every state a program can reach and checking a property in each. Real programs have too many states for that, so a *bounded* model checker caps the search: it unrolls each loop a fixed number of times and limits input sizes. Within the cap the search is exhaustive.

Kani, an open-source tool from AWS, does this for Rust. Its documentation says Kani will either prove a property, disprove it with a counterexample, or run out of resources. Without being asked, it checks for many kinds of *undefined behavior* (operations the language gives no meaning to, such as reading freed memory), which matters most inside `unsafe` blocks where the compiler stops checking. It also checks for panics such as `unwrap()` on `None`, for arithmetic overflow, and for any assertion or function contract you write.

You write a *proof harness*, which looks like a test except that inputs come from `kani::any()`, meaning "any value of this type":

```rust
fn midpoint(a: u32, b: u32) -> u32 {
    (a + b) / 2
}

#[cfg(kani)]
#[kani::proof]
fn check_midpoint() {
    let a: u32 = kani::any();
    let b: u32 = kani::any();
    let m = midpoint(a, b);
    assert!(m >= a.min(b) && m <= a.max(b));
}
```

Kani reports an overflow in `a + b` and gives values that trigger it. Rewrite the body as `a.min(b) + (a.max(b) - a.min(b)) / 2` and the harness passes. There is no loop here, so the pass covers all four billion squared pairs.

Add a loop over a slice and the bound appears. The harness has to cap the slice length, say at four elements, and Kani lets you set the unrolling depth with `#[kani::unwind(N)]`. A pass then means that no slice of up to four elements breaks the assertions. A slice of five was never examined.

## What it has found

KLEE was run on more than 452 programs, over 430,000 lines of code in total, and found 56 serious bugs, ten of them in GNU COREUTILS. On the 89 COREUTILS tools, its generated tests covered over 90% of lines per tool on average. An 89-hour run beat the developers' own test suite, built over fifteen years, by 16.8% of line coverage. In the HiStar kernel, it found that `safe_addptr` checked overflow with `r < a` alone. On the 32-bit build, with 64-bit inputs, that check missed overflows for very large values of `b`, letting a malicious process reach memory outside its control.

AWS reports that Firecracker engineers used Kani on code that ordinary testing could not cover reliably. The rate limiter's dependence on the system clock made tests unreliable, and the VirtIO stack's interaction with guest memory produced a state space impossible to cover by other means. Kani found five bugs in the rate limiter, the most significant a rounding error that let guests exceed their I/O bandwidth by up to 0.01% in some cases. It found one in VirtIO: an untrusted guest could set up a queue that partially overlapped the MMIO memory region and crash Firecracker on boot. In the hifitime library, Kani helped fix at least eight categories of bugs in one pull request, mostly near zero and the maximum and minimum durations, in equality, negation, addition and subtraction. The library already had over 74 integration tests.

## Where it breaks

**Path explosion.** Every symbolic branch can double the number of paths. With a 1 GB memory cap, KLEE held up to 95,982 states at once on `hostid` alone. Solving dominates the cost: before optimization, the solver took 92% of KLEE's run time on average.

**Loops.** A loop whose exit condition depends on a symbolic value can fork without end. KLEE spreads its time across paths so that one such loop cannot starve the rest. A bounded checker simply cuts the loop at N.

**The heap.** When a pointer could refer to several objects, KLEE copies the whole state once per object. Memory objects must have concrete sizes. Even so, one COREUTILS tool, `sort`, needed an edit to shrink a large buffer that the solver could not handle.

**The environment.** Files, networks and system calls are not code the tool can see. KLEE replaces about 40 system calls with roughly 2,500 lines of C models. A result about a model is only as good as the model, and the KLEE authors report false positives in practice from non-determinism and from bugs in KLEE or its models.

**Unsupported features.** KLEE did not support symbolic floating point, `longjmp`, threads or assembly. Kani supports a fair amount of Rust but not all of it. Concurrency is the example its documentation gives.

**Bounds.** A bounded pass is a statement about sizes up to N, not a proof for all sizes.

## Green about what

A pass covers the paths explored, the inputs within the stated bounds, the checks the tool performs by itself, and the assertions someone wrote. It leaves out paths not reached before time ran out, sizes past the bound, behavior inside environment models, and anything nobody asserted. The KLEE authors are plain about the last point: KLEE checks low-level errors and user assertions, while developer tests check that output is correct.

Assumptions narrow things further. Kani's `kani::assume(cond)` tells the checker to ignore inputs where `cond` is false. An assumption that is too tight can exclude every interesting input, and the harness will pass with nothing left to check. A proof answers exactly the question it was asked.

## When to reach for it

Reach for it on small, dense code with many edge cases: arithmetic, parsers, encoders, rate limiters, time calculations. Reach for it on `unsafe` Rust and on C, where memory errors are the main risk. Reach for it when two implementations should agree, and on code that takes input from parties you do not trust, such as guest VMs, user processes or network peers.

Avoid it for whole systems end to end, heavily concurrent code, and behavior that lives mostly in the file system or network.

AWS places Kani on a ladder of tools for Rust: built-in tests, then Miri and sanitizers, then fuzzing and property-based testing, then lightweight automated reasoning tools such as MIRAI and Kani, and finally tools such as Creusot and Prusti for more involved proofs. The Bolero framework lets one harness run under both fuzzers and Kani, so moving one rung up costs little.

## When an agent writes the harness

The Kani team asked ChatGPT to write code, checked the code with Kani, and fed the failures back until it passed. Their conclusion was that generated code does not always do what it is supposed to, and that a verifier catches bugs, corner cases and unexpected behavior the generator missed.

An agent can now write the code and the harness together, which makes the harness the thing to read. Ask five questions:

- **Inputs.** Which inputs are symbolic, and which are fixed?
- **Bounds.** What lengths and loop depths were allowed?
- **Assumptions.** What does `assume` exclude, and is anything left?
- **Assertions.** Do they state what the code should compute, or only that it does not crash?
- **Outcome.** Did the tool prove the property, find a counterexample, or run out of resources?

Two habits help. Have the agent plant a deliberate bug and confirm the harness catches it. And turn every counterexample into an ordinary unit test, so the bug stays found after the checker is gone.
