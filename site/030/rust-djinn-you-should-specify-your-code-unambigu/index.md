# rust-djinn: You Should Specify Your Code Unambiguously (and Prove That You Did)

Berreta Futura · 2026-12-14 · ARTICLE · Simon Henniger

[Article](https://berreta.franleplant.com/030/rust-djinn-you-should-specify-your-code-unambigu/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

- [Writing wishes instead of code](https://berreta.franleplant.com/030/rust-djinn-you-should-specify-your-code-unambigu/#section-writing-wishes-instead-of-code)
- [The unambiguity constraint](https://berreta.franleplant.com/030/rust-djinn-you-should-specify-your-code-unambigu/#section-the-unambiguity-constraint)
- [Gzip](https://berreta.franleplant.com/030/rust-djinn-you-should-specify-your-code-unambigu/#section-gzip)
- [Next](https://berreta.franleplant.com/030/rust-djinn-you-should-specify-your-code-unambigu/#section-next)

I have a program that grants wishes, as long as I state them precisely. I write a Rust function as a list of constraints inside a `djinn!` block, and an LLM writes code that it must prove, to Lean via Aeneas, satisfies exactly those constraints. It must also prove the spec is unambiguous: that no implementation with different outputs would satisfy it. Then an optimizer loop hillclimbs on speed, keeping only versions that stay proven and get faster. On gzip decompression, the result narrowly beats every other implementation I tested, in safe Rust, from a spec under 300 lines. It's research code, mostly vibe-coded, and the benchmark covers a single setting.

## Writing wishes instead of code

People have long wanted this: humans write specs, LLMs implement them and prove to a verifier that they're correct. In practice, it's harder. Specs are easy to get wrong, the tooling is painful, and you juggle languages and babysit agents. Currently it's a pain even for formal methods experts.

rust-djinn builds on Aeneas, which translates Rust into Lean. Inside a `djinn!` block, the rules of imperative Rust don't hold. The body is a sequence of assertions, and a `for` loop is a universal quantifier, not a loop. Nothing in it is directly executable.

`cargo djinn implement` turns each block into proof obligations, spawns an LLM agent to write the code and the proofs, and checks them. The programmer never touches Aeneas or Lean. Because I spawn an agent, I can use subscriptions instead of API billing. `cargo djinn optimize` keeps spawning agents; each round must re-prove correctness and beat the benchmark, or it's discarded. I can treat the LLM as a compiler and not review its code: I know the spec, and I trust Lean to check it.

## The unambiguity constraint

What if the spec is wrong? This is the spec elicitation problem. Here, the particular danger is underspecifying. Drop the permutation requirement from a sort:

```rust
djinn! {
    pub fn sort_broken(v: &[i32]) -> r: Vec<i32> {
        // Sorting doesn’t change the length of my list…
        v.len() == r.len();
        // … and after sorting, the list is sorted
        for i in 0..r.len() - 1 { r[i] <= r[i + 1]; }
    }
}
```

Now the function could return all zeros, a ticking time-bomb in an optimization loop. So rust-djinn adds a proof obligation that no substantially different implementation would satisfy the spec, except where the spec explicitly allows it. That rejects the broken sort and accepts the correct one. A spec novice will fight this constraint, much as one fights the borrow checker, so I built a smoke check that searches part of the space and offers a counterexample. Your spec can still be wrong, but the behavior stays as correct, or as wrong, as the first implementation.

## Gzip

With LLM help, I translated Kim Morrison's lean-gzip spec into Djinn: under 300 lines, including compression. Nothing in it looks fast:

```rust
pub rel bit(s: &[u8], i: int) -> b: int {
    0 <= i < 8 * s.len();
    b == (s[i / 8] / 2.pow(i % 8)) % 2;
}
```

No external C, no unsafe Rust, no inline assembly or explicit vector instructions. Codex and Claude Code alternated for 100 optimization rounds, finding things like 11-bit Huffman lookup tables and whole-token decoding from a 64-bit bit window. The agents generated 845 lines of Rust and 8,861 lines of Lean proofs that no human had to read.

| Decoder | MiB/s | Human-owned LoC |
|---|---|---|
| djinn-gzip | 787 | 277 (spec) |
| libdeflate | 657 | 1,159 (1,793 with x86 SIMD) |
| zune_inflate | 652 | 1,413 |
| miniz_oxide | 445 | 2,230 |
| lean-gzip | 283 | 322 (spec) |

The headroom over libdeflate is small, and it could sometimes win depending on the dataset. I tested one setting, a file already in memory, while the others support streaming. There's likely some overfitting to the architecture and benchmark data. I don't claim the LLM is a superhuman optimizer: prior implementations were probably in the training data, and the credit for the techniques goes to their authors. The point isn't a faster gzip, but a verified one in safe Rust that's no slower than the fastest hand-optimized C.

On compression, rust-djinn reaches similar ratios to lean-gzip but is a bit slower at low levels and faster at higher ones.

## Next

I want to try more algorithms and codecs, build better hillclimbing harnesses, and make rust-djinn ready for production, including the IDE support and LSP server. The code is at https://github.com/shenniger/rust-djinn.

## Original sources

- [rust-djinn: You Should Specify Your Code Unambiguously (and Prove That You Did)](https://henniger.dev/post/djinn/)
