# What formal verification is in reality

Berreta Futura · 2026-11-30 · ARTICLE · formalverification.fail

[Article](https://berreta.franleplant.com/024/what-formal-verification-is-in-reality/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [Percolator](https://berreta.franleplant.com/024/what-formal-verification-is-in-reality/#section-percolator)
- [Checkers that accepted False](https://berreta.franleplant.com/024/what-formal-verification-is-in-reality/#section-checkers-that-accepted-false)
- [Proofs of the wrong thing](https://berreta.franleplant.com/024/what-formal-verification-is-in-reality/#section-proofs-of-the-wrong-thing)
- [Bugs beside the proof](https://berreta.franleplant.com/024/what-formal-verification-is-in-reality/#section-bugs-beside-the-proof)
- [What “verified” means](https://berreta.franleplant.com/024/what-formal-verification-is-in-reality/#section-what-verified-means)

Bugs slip past proofs, the proofs themselves contain errors, and people argue over what "verified" means. On Nov 28, 2026, Anatoly Yakovenko offered $420.69 to anyone who could hack Percolator, a Solana perpetual futures exchange written in Lean, and called it "literally cannot be hacked." Its own documentation limits the proofs to the properties it explicitly modeled. Lean's kernel, its standalone checker, and an independent checker have each accepted proofs of `False` this year.

## Percolator

Round one's 70 USDC prize left the vault; Clawd later claimed credit, citing a close/revive type confusion that forged insurance shares. A second-round bounty was paid after an insurance pool was drained. Yakovenko later said all 16 earlier Rust versions had been drained or had a loss-of-funds bug within 24 hours. Sprunky traced public findings to versions 12 and 16 and could not verify the 24-hour window.

## Checkers that accepted `False`

- **Lean kernel, Aug 2026:** accepted a proof of `False` after earlier comparisons filled its cache. A separate error fooled both Lean and nanoda, an independently written checker. Lean 4.33.1 fixed all reported soundness issues.
- **Lean 4.36.0, Nov 2026:** the standalone checker skipped a declaration in one compiled module, then trusted it while checking another. Export-based checks rejected the proof. The mode was removed.
- **Nanoda, Oct 2026:** accepted two more proofs of `False`, both fixed.
- **Trail of Bits, Sep 2026:** "proved" Fermat's Last Theorem in 20 lines. Lean's logic returned an empty string for an out-of-range slice; compiled code returned the whole string. The proof relied on `native_decide`, which trusts the compiler.

## Proofs of the wrong thing

- **Silo, 2023:** the proof assumed utilization never exceeds 100%. The live contract could, inflating interest. Silo paid 100,000 USDC and reported no user losses.
- **Notional, 2022:** a rule meant to catch double-counted collateral was true in every state. The bounty was $1 million plus 100,000 NOTE.
- **HACL\*, 2026:** twice found errors in its own specifications; the BLAKE2 spec mishandled a keyed hash of an empty message.
- **SSH, 2023:** a proof assumed packet counters started at zero. They didn't, and initial encrypted messages could vanish unnoticed.
- **Raft, 2026:** the model treats each node's operations as atomic; HashiCorp's code doesn't. Antithesis saw replicas commit different data at the same log position.

## Bugs beside the proof

Cantina found three CompCert bugs in the C front end, the Windows calling convention, and the assembly printer. Yxv6 lost a saved directory after a crash; developers traced it to the unverified FUSE wrapper. seL4 17.0.0 fixed kernel crashes in verified configurations, and its maintainers explain where the proofs end.

## What "verified" means

Lauren Tan asks whether the model still describes the code that runs, and whether the specification says what the developer intended: "It could be proving false is true." Robert Chen, on Anthropic's work extending fuzz harnesses with proofs: "nothing more nothing less."

## Original sources

- [What formal verification is in reality](https://formalverification.fail/)
