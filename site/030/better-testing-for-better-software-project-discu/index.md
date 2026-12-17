# Better testing for better software - Project Discussion

Berreta Futura · 2026-12-14 · KEY IDEAS · Jon Seager

[Article](https://berreta.franleplant.com/030/better-testing-for-better-software-project-discu/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

Despite billions of lines of tests, new bugs appear every day. I believe we will build better software with agents than we ever have, because agents can lower the barrier to rigorous techniques: properties, simulations, models and proofs. They cannot do the thinking. That stays with us.

**Hand-written tests cannot enumerate the failures that matter.** Take a test that writes to a database, restarts it and checks the value survived. A crash can happen in many places and leave the database in many states, and I would struggle to list every sequence worth testing. I can, however, state the property: an acknowledged write must persist after a restart.

**Property-based testing checks what must always be true against many generated inputs.** You define the shape of your inputs, then reduce expectations to plain statements, such as "adding an element to a set should not result in duplicates." Generators produce cases and hunt for counter-examples. Tests run slower, and good generators are hard to write.

**Deterministic simulation testing controls time, randomness and I/O so that every failure can be replayed.** The simulator speeds up the clock and injects faults, and the same seed reproduces the same bug. It is very hard to retrofit. FoundationDB was built this way from day one. Polar Signals retrofitted it to FrostDB's Go implementation and found data loss and duplication bugs before their Rust rewrite.

**Model-based tests and proofs give the strongest guarantees at the steepest cost.** A model acts as an oracle, checked against the real system at every step. A proof establishes a property for every case its assumptions admit. The seL4 correctness proof reportedly took about 11 person-years, against 2 for the kernel itself. At the scale of a Linux distribution, complete proof is, in my opinion, fiction, but critical components such as cryptography libraries could benefit.

**Agents close the gap in tooling and knowledge.** Three engineers on Canonical's Dqlite team produced two machine-checked Raft safety proofs, over 10,000 lines, with most of the writing delegated to agents. Along the way they found that an existing etcd Raft invariant was false. Deciding which behaviour to preserve remains an engineering decision, and humans should spend their time on it.

## Original sources

- [Better testing for better software - Project Discussion](https://discourse.ubuntu.com/t/better-testing-for-better-software/92889) · 2026-12-07
