# Proof assistants and verified programs

Berreta Futura · 2026-12-01 · GUIDE · Gernot Heiser, Xavier Leroy, K. Rustan M. Leino

[Article](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [What a proof is](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#section-what-a-proof-is)
- [Auto-active verifiers: Dafny and Verus](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#section-auto-active-verifiers-dafny-and-verus)
- [Proof assistants: Lean and Coq](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#section-proof-assistants-lean-and-coq)
- [A green result is green about what?](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#section-a-green-result-is-green-about-what)
- [The landmarks and their cost](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#section-the-landmarks-and-their-cost)
- [When to reach for it](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#section-when-to-reach-for-it)
- [Proofs and AI-written code](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#section-proofs-and-ai-written-code)

A test checks the inputs someone thought to try. A proof covers every input. To prove a program correct you write down exactly what it must do, which is the **specification**. A tool then checks a step-by-step argument that the code always does it. Two families of tool exist. **Auto-active verifiers** such as Dafny and Verus take annotations you write beside the code and hand the reasoning to an automatic solver. **Proof assistants** such as Lean and Coq (now Rocq) check proofs that are built more by hand. The landmarks are seL4, an operating-system kernel, and CompCert, a C compiler. Both are proved correct by machine. The price is effort: seL4's proofs run to well over a million lines. A proof is also only as good as its specification. That last point matters more now that AI agents write code. A proof checker rejects a bad proof no matter who wrote it, but it will not reject a bad specification.

## What a proof is

A few words carry the whole subject.

- **Specification**: the promise the code makes, written exactly. For example: "the output is sorted."
- **Theorem**: the specification in a language a computer can read.
- **Proof**: the argument that the code meets the theorem, broken into steps a computer can check.
- **Proof checker**: the program that checks each step. If one step fails, it refuses the whole proof. Its trusted core, called the **kernel**, is kept small so that people can trust it.
- **Assumption**: a fact the proof takes as given. The proof is only as sound as its assumptions.

## Auto-active verifiers: Dafny and Verus

In Dafny you annotate a method with a **precondition** (`requires`), which is what must be true when the method is called. You also give a **postcondition** (`ensures`), which is what the method guarantees when it returns. Dafny turns these into logical questions and passes them to Z3, an automatic solver for logic and arithmetic of the kind called an SMT solver. You write the claims and the solver finds the argument. That division of labour is what "auto-active" means.

Here is an example from the Dafny tutorial:

```dafny
method MultipleReturns(x: int, y: int) returns (more: int, less: int)
  requires 0 < y
  ensures less < x < more
{
  more := x + y;
  less := x - y;
}
```

Without the `requires` line, Dafny rejects the method, and it is right to. If `y` is zero or negative, `more` is not greater than `x`. The precondition shifts that duty to every caller, and Dafny checks each call site as well. Loops need a **loop invariant**, a fact that holds before the loop and after every pass through it, because Dafny cannot guess how many times a loop runs. Dafny also proves that there are no out-of-bounds indexes, no null dereferences and no division by zero, and that code terminates, except in loops marked as exempt.

Verus applies the same approach to Rust. Specifications and proofs are written in Rust syntax and checked by Rust's type checker. Rust's ownership rules already handle most of the reasoning about memory and aliasing, so the solver can treat the code almost as if it were a pure functional program. Verus adds no run-time checks. Its documentation is frank about one limit: SMT solvers "usually cannot automatically perform proofs by induction." The workaround is to write a recursive function whose `ensures` clause states the induction hypothesis.

## Proof assistants: Lean and Coq

A proof assistant asks more of you and trusts less. You build the proof in **tactics**, which are small proof steps that the tool applies on your command. Xavier Leroy describes this for Coq: most proofs "consist in sequences of tactics … entered by the user," and Coq then rechecks the result with "a small kernel verifier."

Here is a theorem from Osprey, an experimental language that proves some of its own compiled code. It is written in Lean, about the instructions Osprey's compiler produces for a function that appends to a list:

```lean
theorem compiledGrow (xs : List α) (x : α) :
    execute x ⟨[(0, xs)], []⟩ emitted = some (xs ++ [x]) := by rfl
```

Read it this way. For any list `xs` and any item `x`, run the compiler's actual output (`emitted`) against a model of memory, and the run ends without a failure and returns `xs` with `x` on the end. The model fails if memory is freed twice or leaked. `by rfl` tells Lean to evaluate both sides and compare them. Lean does this without knowing what is in the list, so the result holds for every list.

Auto-active tools feel like programming with stricter types, and they handle most everyday code. Proof assistants are for cases where the solver gives up or where the mathematics is deep. Induction, compiler correctness and the meaning of a programming language fall in that territory.

## A green result is green about what?

A proof answers the question you asked, and only that one. The Dafny tutorial shows this with a method that is meant to compute an absolute value:

```dafny
method Abs(x: int) returns (y: int)
  ensures 0 <= y
{
  y := 0;
}
```

This verifies. The specification permits it, along with every other method that returns a non-negative number. Dafny reasons about the whole set of methods a specification allows, not the one you had in mind. A tighter specification shrinks that set to a single member: `ensures 0 <= y && (y == x || y == -x)`.

Every proof also rests on what lies outside it. Gernot Heiser names three assumptions behind seL4: that the hardware behaves as expected, that the specification matches what people expect, and that the theorem prover is correct. He calls the third "the least concerning," because the Isabelle/HOL core is a few tens of thousands of lines and has checked many proofs. The second he calls "a difficult one." He also names a benefit that is easy to miss: machine-checked reasoning "forces people to make those assumptions explicit."

## The landmarks and their cost

**seL4** is a microkernel: the small privileged core of an operating system, of the order of ten thousand lines of code. In 2009 it became the first OS kernel with a machine-checked proof that its C code is correct. Formally, the C code **refines** an abstract model, which means it can only do things the model allows. That proof took 200,000 lines. The proofs now total "well over a million lines, most of this manually written." A second, automatic chain of tools proves that the compiled binary matches the C code, a method called **translation validation**. Code changes to the kernel are accepted only if the proofs still pass. The security proofs do not yet cover timing channels, the route used by attacks such as Spectre.

**CompCert** compiles a large subset of C to PowerPC assembly in 14 passes through 8 intermediate languages, each proved to preserve the program's meaning. Leroy reported 42,000 lines of Coq and about three person-years of work, with 76% of the lines devoted to the proof itself. On a small benchmark suite, its code ran about 7% slower than `gcc -O1` and 12% slower than `gcc -O2`. Its guarantee still depends on the unverified parser, assembler and linker, and on the formal meaning given to C.

## When to reach for it

Prove code when a failure would be very costly and the property can be stated in a sentence. Good candidates are kernels, compilers, cryptography, memory management, and arithmetic that must not drift, such as Osprey's proof that a pan dial never changes loudness. Prove small cores and test or monitor the rest.

Do not reach for it when you cannot say what "correct" means, when the code changes faster than any specification could keep up, or when the risk lies in performance or appearance. A proof about loudness, Osprey notes, "says nothing about speed or about how the screen looks."

## Proofs and AI-written code

Dafny's tutorial says the tool "lifts the burden of writing bug-free *code* into that of writing bug-free *annotations*." That transfer of burden is why proof suits code written by agents. The checker does not care who wrote a proof, and a wrong proof fails no matter how confident its author sounds. An agent can attempt a proof again and again, and only the checker's verdict counts.

The checker still cannot tell you whether the theorem says what you meant. That part remains your job. When an agent reports that something "verifies," check these:

- **The specification.** Read every `requires` and `ensures`. Would `y := 0` satisfy them?
- **The assumptions.** Proof languages have ways to take a claim on trust, such as Dafny's `assume` or Lean's `sorry`. Each one is a hole in the proof.
- **The code under proof.** Is it the shipped code or a copy? Osprey reads its real source and compiler output every time the proofs run, so that "a proof cannot pass against an out-of-date copy."
- **The break test.** Change the code on purpose. Osprey's checks delete a line or change one digit and require the proof to fail. "A proof that still passes against broken code would be proving nothing about that code."

Figure · [The Osprey Proof Workbench showing the theorem p ∧ q → q ∧ p, its five-step proof, the hypotheses hp : p and hq : q, and the badge Checked by the Osprey kernel.](https://berreta.franleplant.com/025/proof-assistants-and-verified-programs/#figure-figure-1)

## Original sources

- [Getting Started with Dafny: A Guide](https://dafny.org/dafny/OnlineTutorial/guide)
- [Verus overview (Verus Tutorial and Reference)](https://verus-lang.github.io/verus/guide/)
- [Formal Verification](https://www.ospreylang.dev/docs/proofs/formal-verification/) · 2026-11-28
- [Functional Programming in Lean](https://lean-lang.org/functional_programming_in_lean/)
- [The seL4 Microkernel – An Introduction](https://sel4.systems/About/seL4-whitepaper.pdf)
- [Formal verification of a realistic compiler](https://xavierleroy.org/publi/compcert-CACM.pdf)
