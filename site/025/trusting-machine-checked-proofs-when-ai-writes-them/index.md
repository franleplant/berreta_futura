# Trusting machine-checked proofs when AI writes them

Berreta Futura · 2026-12-01 · GUIDE · Kevin Buzzard, Leonardo de Moura

[Article](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [The parts of a checked proof](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/#section-the-parts-of-a-checked-proof)
- [Is it the right statement?](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/#section-is-it-the-right-statement)
- [Does it compile, and does it prove that statement?](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/#section-does-it-compile-and-does-it-prove-that-statement)
- [Is the checker itself sound?](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/#section-is-the-checker-itself-sound)
- [What agents can do now](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/#section-what-agents-can-do-now)
- [What the human checks](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/#section-what-the-human-checks)
- [What green means](https://berreta.franleplant.com/025/trusting-machine-checked-proofs-when-ai-writes-them/#section-what-green-means)

A machine-checked proof is an argument that a small, trusted program has verified step by step. When an AI agent writes the proof, the checker still does its job, but the job is narrow. It confirms that the proof establishes the statement as written. It does not confirm that the statement says what anyone meant. A human reviewing an AI-written proof should spend little time on the proof and most of it on the statement. Then they should confirm four things:

- The formal statement matches the intended claim.
- The code compiles.
- Nothing in the untrusted code quietly changed the statement's meaning.
- The result survives more than one independent checker.

Agents can already produce such proofs at scale. Judging what they proved is still human work.

## The parts of a checked proof

A **proof assistant** is a program in which you write mathematical statements and proofs in a precise language, and it rejects anything that does not follow. Lean and Rocq are proof assistants. Dafny and Verus are **program verifiers**: you write code alongside its **specification** (spec), a formal description of what the code must do, and the tool checks that the code meets it.

Three pieces matter:

- **The statement**, or spec, is the claim.
- **The proof** is the argument.
- **The kernel** is the small core of the proof assistant that checks the argument against the claim. It is kept small so people can trust it.

Everything you must believe without checking is the **trusted base**. In Lean that means the kernel, the definitions the statement uses, and the **axioms**, the starting assumptions of mathematics accepted without proof. The proof is not in the trusted base. It can run to millions of lines and nobody needs to read it.

That is the bargain. A proof from a student, a colleague or an agent running overnight meets the same kernel, so the author stops mattering. The statement never stops mattering.

## Is it the right statement?

The Xena blog, which in November 2026 set out how to read the phrase "checked in Lean", opens with this:

```lean
def FermatsLastTheorem : Prop :=
  ∀ a b c n : ℕ, n ≥ 3 → a^n + b^n ≠ c^n
```

It compiles and looks like Fermat's Last Theorem. It is false, because Lean's natural numbers `ℕ` include 0, and a = b = c = 0 with n = 3 is a counterexample. No proof of it will ever compile, so this error gets caught. The dangerous error runs the other way: a statement too weak, so a proof succeeds and proves less than it claims.

A September 2025 benchmark for **vericoding**, meaning AI writing verified code from formal specs, records such a case. The spec was meant to describe sorting a list and removing duplicates. It required two things:

- x is in the result exactly when x is in the input and appears once in the result.
- The result is sorted.

A model returned the empty list and proved it correct. For the empty list, "x is in the result" is false, and "appears once in the result" is also false, so the two sides agree for every x. The proof was valid and the spec was wrong.

Real statements are often harder to read. OpenAI's October 2026 release of 722 mathematics papers included Lean code for around 45% of them. Xena counts that of those 290, around 38 do not even state the paper's main theorem, and notes that OpenAI never claimed they did. Paper 194 claims Lech's multiplicity conjecture in full, but its Lean headline theorem is the paper's Corollary 5.4.

Some statements are buried in definitions:

- A proposed Lean statement of the Hodge conjecture rests on over 10,000 lines of definitions missing from Mathlib, Lean's human-reviewed mathematics library.
- Axiom's proof of the classification of finite simple groups is stated in a file that imports over 250,000 lines of AI-generated code. About 5,600 of those lines are the definitions that matter, including the sporadic groups. Xena has met no one who claims to have checked them carefully. It observes that the strongest evidence the statement is correct is that Axiom's code proves it.

One can picture a library of flawless proofs, each about something slightly different from what its title says. The only defence is to read the statement line by line, with every definition it leans on.

## Does it compile, and does it prove that statement?

Compiling can be expensive. Anthropic's Lean formalization of Fermat's Last Theorem ran to 13 million lines. Xena's author could not build it until given a machine with 96 cores and 500 GB of memory. OpenAI's 640,000-line Navier–Stokes proof builds on a laptop. Either way, build AI-generated code in a **sandbox**, an isolated environment, because it can do anything once it runs.

Compiling is not enough. The proof imports untrusted code, and somewhere in it a definition could redefine `x^n` to mean 37. The theorem in the proof file would then look identical to the one in the statement file and mean something else. Or a new axiom could simply assert the theorem.

Lean's maintainers say plainly that `lake build`, the ordinary build command, "does not protect users from adversarial proofs." They add: "We consider AI-generated proofs a potential source of malicious proofs."

Their answer is **comparator**:

1. Put the statement in a trusted file that imports little beyond Mathlib.
2. Put the proof in an untrusted file.
3. Run comparator. It checks that the two theorems are identical and that the proof uses only the standard axioms.

It also catches the crude cheats the vericoding benchmark had to filter by hand, such as Lean's `sorry`, a placeholder that accepts a goal without proof.

## Is the checker itself sound?

A kernel is **sound** if it never accepts a proof of `False`. Once `False` is proved, anything follows.

Lean's kernel has not always been sound. Lean's lead developer's postmortem describes a hunt from July 30 to August 20, 2026, in which an OpenAI internal model found several kernel bugs. It exploited each one to make the official kernel accept `False`. It also broke the **runtime**, the low-level machinery Lean runs on, in two ways:

- It overflowed a reference counter to corrupt memory.
- It exploited a known bug in an old version of GMP, an arithmetic library the Linux build used.

All were fixed in Lean v4.33.1 on August 21. Groups using publicly available models reported no bugs.

The defence is independent kernels. Lean now has several, written separately, such as `nanoda`, `lean4lean` and `ind-models`:

- For most of the logic bugs, both `nanoda` and `ind-models` rejected the bogus proof.
- For one bug, `nanoda` accepted it but `ind-models` rejected it.
- Both runtime exploits are rejected by any checker not built on the Lean runtime.

So the paranoid check reruns the proof through all of them. Xena calls it `lake comparator --paranoid`. The Lean team plans `lake check --paranoid` from v4.35.0. An exploit would then need undiscovered bugs in many independent systems at once. One caution from the postmortem: a verified kernel written in Lean still inherits any bugs in Lean's runtime.

Rocq has the same shape. Anthropic lists what its proofs trust:

- the formal models of RISC-V and of Linux processes
- the exact theorem statements
- the Rocq checker, and beneath it the hardware, the operating system and the OCaml compiler

## What agents can do now

The September 2025 vericoding benchmark had 12,504 specs:

- Off-the-shelf models succeeded on 82% in Dafny, 44% in Verus and 27% in Lean.
- On a separate Dafny verification set, the best result rose from 68% in June 2024 to 96% for the combined models.
- Among the successes, roughly 9% of specs were too weak and another 15% were poor translations.

Those figures are over a year old. Since then:

- **Anthropic, October 2026.** Claude proved, in about 180 million lines of Rocq, that 239 fuzz-test entry points across 123 open-source libraries never crash on any input under 64 MB, under stated assumptions. Writing the proofs uncovered bugs that fuzzing had missed.
- **Google DeepMind, November 2026.** Teams of Gemini 4 agents improved quantum algorithms and proved each result in Lean, cutting one fusion calculation's cost by 11.8×. The researchers describe their own role as setting the research direction by specifying the problems.

Proofs are getting cheap. Statements are not.

## What the human checks

- **Read the statement and every definition under it.** Try the trivial cases: zero, the empty list, a program that does nothing. If one satisfies the spec, the spec is too weak.
- **Read the model of the world.** Anthropic's proofs cover single-threaded, static RISC-V binaries linked against musl libc. Most people run these libraries on x86 or ARM with glibc.
- **Build in a sandbox, then run comparator.** Confirm the statements match and only standard axioms appear.
- **Recheck with independent kernels** when the stakes justify the compute.
- **Watch for rewritten targets.** Claude could have made any no-crash theorem provable by rewriting the program never to crash. Anthropic penalized patches and audited them.
- **Do not extend the proof's credit to the prose.** A paper on the Navier–Stokes write-up found places where the PDF argument and the Lean proof diverge. A checked Lean proof says nothing about the PDF beside it.

## What green means

A green result from a checked proof means one thing: this argument establishes this statement, given these axioms, these kernels and these models of the machine. It is silent on whether the statement was the one wanted, whether the model matches the hardware, and whether the accompanying paper is right. The checker answers the question it was asked. Writing that question is still the human's job.

## Original sources

- [“…and the proof is checked in Lean”](https://xenaproject.wordpress.com/2026/11/12/and-the-proof-is-checked-in-lean/) · 2026-11-12
- [Postmortem for the Kernel Soundness Bug Hunt — Leonardo de Moura](https://leodemoura.github.io/blog/2026-8-24-postmortem-for-the-kernel-soundness-bug-hunt/) · 2026-08-24
- [A benchmark for vericoding: formally verified program synthesis](https://arxiv.org/pdf/2509.22908)
- [LLMs are making formal software verification feasible at a much larger scale](https://www.anthropic.com/research/formal-verification) · 2026-10-22
- [Finding faster quantum algorithms with agents and formal verification](https://deepmind.google/blog/finding-faster-quantum-algorithms-with-agents-and-formal-verification/) · 2026-11-23
