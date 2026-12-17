# Why simple theorems are enough for real software

Berreta Futura · 2026-12-14 · KEY IDEAS · Luke Champine, Harshikaa Agrawal, Aditya Tewari, Liam DeVoe, Archana Burra, Isabella Hampton, Rajashree Agrawal, Jason Gross

[Article](https://berreta.franleplant.com/030/why-simple-theorems-are-enough-for-real-software/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

Formal verification can scale only if humans can audit the theorems, and simple, program-agnostic theorems such as "this binary never crashes" capture most of what matters. Real code is optimized, so proving even a plain safety property drags the proof through the program's deep correctness. We showed this by verifying zlib at the binary level.

**Auditing, not proving, is now the bottleneck.** Agents can generate proofs in hours. No one will train 10,000 formal verification experts overnight, and handing the audits to the models risks loss of control. Bespoke theorems cannot keep pace, so theorems must apply to thousands or millions of programs.

**Fuzz tests supply the template.** A fuzz test crashes when an invariant breaks, so proving it never crashes proves the invariant. Proving that ASan instrumentation leaves a test's behavior unchanged proves memory safety. For zlib, we proved the round-trip test never crashes for in-memory inputs up to 64 MB and on-disk inputs up to 2⁶³ − 2¹⁶ − 1 bytes.

**A safety proof can demand deep mathematics.** zlib saves memory by writing Huffman-coded bits into the same buffer that holds its unread tokens. If writes overtake reads, a corrupted reference token can point outside the 512-entry table and crash. Proving this cannot happen required reasoning about Huffman optimality, relying in part on an existing proof, and careful measurement of the format's overhead.

**Optimization ties safety to correctness.** Inlining and removed checks make memory safety a global property, not a local one. In a Go example, a copy loop needs no bounds check because sorting never changes an array's length, and the proof must use that fact. The less the code checks at run time, the more the proof has to explain.

## Original sources

- [Why simple theorems are enough for real software](https://theorem.dev/blog/simple-theorems-are-enough) · 2026-12-10
