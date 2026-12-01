---
source_ids:
- getting-started-with-dafny-a-guide-047aecea
- verus-overview-verus-tutorial-and-reference-71806e9e
- formal-verification-35afd046
- functional-programming-in-lean-bd93060e
- the-sel4-microkernel-an-introduction-b7572ec3
- formal-verification-of-a-realistic-compiler-e05de800
content_mode: guide
label: GUIDE
---

A proof of a program is an argument, checked by a computer, that the code keeps a written promise for every possible input. You write the promise (the specification), state it in a precise language (the theorem), and supply an argument (the proof) that a small trusted program (the kernel) checks step by step. Some tools find most of the argument themselves with an automatic solver; others make you build it by hand. The result covers every input, which no test can do, but only for the promise you wrote and only under the assumptions the proof relies on. It is expensive. It also suits AI-written code well, because the checker rejects a bad proof no matter who wrote it.

## What a proof of a program is

Every piece of code makes a promise. A sort promises ordered output. A bank transfer promises that money is neither created nor lost. Formal verification writes the promise down exactly and has a machine check an argument that the code always keeps it.

The project behind the Osprey language names the parts plainly:

- **Specification**: the promise, written exactly.
- **Theorem**: the specification in a language a computer can read.
- **Proof**: the step-by-step argument that the code meets the theorem.
- **Proof checker**: a program that checks every step and refuses the whole proof if one step fails. Its trusted core is the **kernel**, kept small so people can trust it.
- **Assumption**: a fact the proof takes as given. A proof is only as sound as its assumptions.

The difference from testing is one of coverage. A test runs the code on inputs someone picked. Edsger Dijkstra put the limit this way: "Program testing can be used to show the presence of bugs, but never to show their absence." A proof that checks covers every list length and every integer, including the ones nobody thought to try.

## Two ways to build a proof

**Auto-active verifiers**, such as Dafny and Verus, let you write ordinary code with annotations attached. A solver then tries to discharge them, which means it tries to show automatically that each one holds. Dafny is built on the Boogie system and the Z3 solver. Verus does the same job for Rust and also uses Z3. When the solver succeeds you write almost no proof at all. When it fails you add hints: an intermediate assertion, a loop invariant, a helper lemma.

The Verus guide is frank about the limit. Solvers handle simple facts about booleans and integer arithmetic on their own, but "usually cannot automatically perform proofs by induction." In Verus you supply the induction yourself by writing a recursive function whose `ensures` clause states the induction hypothesis.

**Proof assistants**, such as Lean and Coq (now called Rocq), make you build the proof explicitly. You enter a sequence of tactics, small proof steps such as "split this goal into cases" or "rewrite with this equation," and the tool records the result as a proof term. A small kernel re-checks that term. Xavier Leroy describes Coq this way: some decision procedures automate parts, "but most of the proofs consist in sequences of tactics entered by the user." The work is harder, and the tool can state almost anything mathematics can.

## A small example in Dafny

Dafny's annotations are few:

- `requires` is a precondition, something the caller must make true.
- `ensures` is a postcondition, something the method guarantees on return.
- `invariant` is a fact about a loop that holds on entry and after every pass.

Here is an absolute-value method with a promise that looks reasonable:

```dafny
method Abs(x: int) returns (y: int)
  ensures 0 <= y
{
  y := 0;
}
```

Dafny accepts it. The body returns zero for every input, and zero is never negative, so the promise holds. The Dafny tutorial makes the point directly: Dafny is "considering, in an abstract way, all methods with those annotations," and the true absolute value is only one of them. A stronger promise shrinks that set to the method you meant:

```dafny
method Abs(x: int) returns (y: int)
  ensures 0 <= y && (y == x || y == -x)
{
  if x < 0 { return -x; } else { return x; }
}
```

Now `y := 0` fails, and the honest body verifies.

This matters beyond the method. Dafny "forgets" the body of every method except the one it is checking. A caller knows only what the `ensures` clauses say. That keeps checking fast and lets each method be verified alone, but it means a weak specification starves every caller of facts they need.

Loops need invariants for the same reason. Dafny cannot know how many times a loop runs, so after the loop it knows only that the loop condition is false and the invariants hold. In the tutorial's search example, the invariant `forall k :: 0 <= k < index ==> a[k] != key` says that everything already examined is not the key. Without it, Dafny cannot conclude that a failed search really missed nothing.

## Landmarks

**seL4** is an operating-system microkernel, the small privileged core of an operating system, of the order of ten thousand lines of C. In 2009 it became, in Gernot Heiser's words, "the world's first OS kernel with a machine-checked functional correctness proof at the source-code level." The proof, written in Isabelle/HOL, shows that the C code is a refinement of an abstract mathematical model: everything the code can do, the model allows. Later proofs extended this down to the compiled binary and up to security properties: confidentiality, integrity and availability. Changes to the kernel are accepted only if the proofs still pass.

**CompCert** is a C compiler, written and proved in Coq by Leroy and colleagues. Its theorem is semantic preservation: if the source program does not go wrong, the compiled code behaves as the source program prescribes. This closes a gap that source-level proofs leave open. A bug-free program compiled by a buggy compiler is a buggy binary.

CompCert also shows a useful trick. Leroy's team did not prove their graph-colouring register allocator correct. They ran it as unverified code and checked each result with a small validator proved correct in Coq. If the check fails, compilation stops. Leroy calls graph colouring "a paradigmatic example of an algorithm that is easier to validate a posteriori than to directly prove correct." The untrusted part can be clever, because the trusted part only has to judge its output.

Lean is newer to this list, but projects such as Osprey now use it to check claims about compiler output and audio code. Osprey's pan-law theorem, simplified for reading, shows the habit of writing assumptions into the statement:

```lean
theorem panEqualPower (pan : α)
    (pythagoras : ∀ θ, cos θ * cos θ + sin θ * sin θ = 1) :
    panLeft pan * panLeft pan + panRight pan * panRight pan = 1
```

The fact that cosine squared plus sine squared equals one is an explicit hypothesis, where any reader can see it.

## What it costs

The cost is the main reason most code is not proved. The seL4 proof was 200,000 lines of proof script in 2009, and the proofs have since grown to "well over a million lines, most of this manually written." CompCert's development was 42,000 lines of Coq and about three person-years of work, and 76% of those lines are the correctness proof rather than the compiler.

Design bends to fit the proof as well. seL4 runs with interrupts disabled inside the kernel, and Heiser notes that its verification "would otherwise be infeasible." CompCert's passes are written in a pure functional style so that they can be reasoned about directly. Performance need not suffer much. Heiser describes seL4 as the fastest microkernel, and on Leroy's small benchmark suite CompCert's code was on average 7% slower than `gcc -O1` and 12% slower than `gcc -O2`.

## What a green result covers

A checked proof says one thing: this code meets this theorem, given these assumptions, if the checker is sound. Each part of that sentence is a place where the real world can differ from the proof.

**The specification.** The `y := 0` example passed. Heiser lists "the spec matches expectations" as one of seL4's three assumptions and calls it "a difficult one."

**The assumptions.** seL4 also assumes the hardware behaves as expected and the theorem prover is correct. Its confidentiality proofs rule out covert storage channels but not, at present, timing channels of the kind Spectre uses. Osprey's audio proofs treat numbers as exact, while computers round them, and the project says measuring that rounding is still open work.

**The trusted base.** Leroy lists what CompCert still asks you to trust: the formal semantics of C and PowerPC, the unverified parser, assembler and linker, the extraction and OCaml toolchain that build the compiler, and Coq itself. He rates Coq the least concern, because proof terms are re-checked by a small kernel.

**Termination.** Unless you prove the code terminates, a proof says only what holds if it finishes. Dafny proves termination using `decreases` clauses, which name a quantity that shrinks on every loop pass or recursive call.

Formal reasoning has one more benefit here. Heiser notes that machine-checked proofs force assumptions into the open: "The advantage of formal reasoning is that you know exactly what this gap is." The gap remains. What changes is that you can read it.

Osprey adds a habit worth copying. Its checks "break it on purpose": they delete a line or change one digit and require the proof to fail. A proof that still passes against broken code proves nothing about that code.

## When to reach for it

Reach for proof when a bug would be very costly and the property can be stated precisely. Kernels, compilers, cryptography, parsers of untrusted input, financial ledgers, and memory management that a compiler inserts on your behalf all qualify. It also pays where code changes often but a property must not, because the proof is re-checked on every change.

Start small. A Dafny or Verus annotation on one function, such as "this index is always in bounds" or "this result is sorted," costs little and catches a class of bugs forever. Save full functional correctness, the seL4 kind, for the core whose failure is not acceptable. Keep testing everything else. A proof about loudness says nothing about speed or how the screen looks.

## Proofs and AI-written code

Proofs suit AI agents better than most tasks do, for the reason CompCert's register allocator showed: an untrusted generator is fine when a trusted checker judges every output. The kernel does not care who wrote the proof. If an agent invents a false step, the proof fails.

A proof answers exactly the question it was asked, so the human's job moves to the question. When you ask an agent for a verified function, read three things yourself.

**The specification.** Is it as strong as you meant, or would `y := 0` pass?

**The assumptions.** Look for hypotheses added to the theorem, and for escape hatches that skip a check. Dafny's `assume` statement and Lean's `sorry` both do this, and both let unproved claims through.

**The binding to real code.** Does the proof read the code that ships, or a hand-copied model? Does it fail when the code is deliberately broken?

If those three hold, a green result means what it says. The agent can do the long, tedious part, and you are left with the short, careful part: deciding what the promise should be.
