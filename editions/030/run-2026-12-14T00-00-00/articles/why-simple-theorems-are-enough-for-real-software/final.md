---
source_ids:
- why-simple-theorems-are-enough-for-real-software-39e11e7d
content_mode: article
label: ARTICLE
---

We verified zlib at the binary level. Because most code is optimized, simple theorems, short program-agnostic statements like "this binary never crashes," capture most of what matters about a program. Proving zlib memory-safe required a lemma about the optimality of Huffman codes. Such theorems are easy to audit and reuse across codebases, so they offer a scalable path to formal verification without bottlenecking on human labor.

## Why simple theorems

Agents can now generate proofs in hours, which makes auditing the bottleneck. We are not going to train 10,000 formal verification experts overnight, nor can we risk a loss-of-control scenario by handing the audits to the models. Bespoke theorems for individual programs cannot keep pace with AI proof generation. What remains is theorems that apply to thousands or millions of programs. That rules out program-specific functional correctness theorems. It does not rule out statements like "this binary does not crash" or "these two binaries have equivalent behavior."

## Theorems from fuzz tests

Fuzz tests give us a template. If a test crashes when an invariant is violated, proving it never crashes proves the invariant holds. Proving that AddressSanitizer (ASan) instrumentation leaves a test's behavior unchanged proves memory safety.

For zlib, one property was that compressing and then decompressing an input returns the original. The fuzz test crashes if the round-trip fails. We proved it never crashes, for in-memory inputs up to 64 MB and on-disk inputs up to 2<sup>63</sup> − 2<sup>16</sup> − 1 bytes, and that its behavior doesn't change under ASan.

## The Huffman lemma

Program-agnostic theorems still require deep, program-specific lemmas.

zlib turns a block of input into tokens. Some encode raw input; others are references to earlier data, whose distances are looked up in a 512-entry table. The tokens are then Huffman-coded into variable-length bit sequences. To save memory, zlib writes those bits into the same buffer that holds the tokens. This is safe only if reads always stay ahead of writes. Otherwise an unread token could be overwritten, and a corrupted reference could point outside the table and crash.

We proved the reuse sound. Doing so took deep reasoning about Huffman codes, relying in part on an existing optimality proof, and careful measurement of the overhead the zlib format introduces. Proving a compression library safe entailed proving important facts about compression itself.

## Why safety gets entangled with correctness

Optimization breaks abstraction barriers. When code is inlined and its checks removed, memory safety stops being a local property of each function and becomes a global property of the whole program. A good programmer separates concerns; a good optimizer couples everything tightly. It becomes hard to prove anything about such a program without proving something about its correctness too.

Take three Go loops that copy a sorted array back into the original. The first checks every index. The second checks once, before the loop. The third checks nothing, because sorting does not change an array's length. All three are safe, but the less the code checks at run time, the more the proof has to explain.

zlib's developers could have allocated a separate buffer. But zlib's mathematical structure permits a single one; the optimization always existed somewhere in program-space. How it was found doesn't matter. If it is sound, verification must grapple with why.

## Takeaway

Lemmas about compression optimality will always be secondary to securing the world's software. Verification at that scale requires program-agnostic theorems, which used to look like a trade-off against deep understanding. As zlib shows, it isn't.
