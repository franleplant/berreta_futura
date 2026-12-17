# NAEST

Berreta Futura · 2026-12-06 · BRIEF · Localhost Research

[Article](https://berreta.franleplant.com/028/naest/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

We've designed NAEST, a nested variant of FAEST that brings watch-only wallets and reusable stealth addresses to post-quantum Bitcoin. FAEST rests entirely on symmetric primitives, chiefly AES, and its signature is a proof of knowledge of an AES key. Hash-based keys, like those behind SHRINCS, offer no arithmetic to work with. A hash-based signature says nothing about what happens inside the hash; a proof can be extended to prove something else, though the verifier adopted in consensus has to understand each new statement.

Off-the-shelf FAEST-128f has a 32-byte public key and a 5,170-byte signature, against 5,777 bytes for SHRINCS' stateless path. In our benchmarks, verification was 1.2–3.27x slower, depending on the machine's instructions. Signing took 0.3 ms on our machine, versus 27–122 ms. Extending FAEST for features like watch-only wallets does change these numbers.

We propose FAEST as a potential alternative to SHRINCS' stateless path, though SHRINCS' native hybrid key format would need to change. Threshold signing, parameter tuning, a BIP, test vectors and a constant-time reference implementation come next. We could find the tradeoffs unacceptable, but we're prepared to help do the research to find out.

## Original sources

- [NAEST](https://lclhost.org/blog/naest/) · 2026-11-30
