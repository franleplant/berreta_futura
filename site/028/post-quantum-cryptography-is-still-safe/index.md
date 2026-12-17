# Post-quantum cryptography is still safe

Berreta Futura · 2026-12-06 · BRIEF · JP Aumasson, Mari Galicer, Christopher Patton, Bas Westerbaan

[Article](https://berreta.franleplant.com/028/post-quantum-cryptography-is-still-safe/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

On November 30, Anthropic published four math papers, with Lean formalization, describing quantum algorithms for Module-LWE and Module-SIS, the lattice problems beneath ML-KEM and ML-DSA. The research is purely theoretical. It doesn't affect deployed cryptosystems, and your encrypted data and connections are still safe.

Two things make the attacks impractical. The hardware doesn't exist: the algorithms need at least billions of logical qubits, while today's machines have thousands. And the runtime is galactic: on deployed parameters it would require more resources than our galaxy holds. Based on the paper's estimates, attacking ML-DSA would cost on the order of 2<sup>*x*</sup>, for *x* above a thousand, against a target of 2<sup>128</sup>, orders of magnitude slower than the best classical attacks.

The work may start a wave of AI-assisted research applying quantum algorithms to lattices. AI doesn't change whether a cryptographic system is secure; it changes how quickly we understand its exact security level. Based on our own risk analysis and the NSA's joint statement, we've moved our target for being fully post-quantum from 2029 to 2027. The results above still hold.

## Original sources

- [Post-quantum cryptography is still safe](https://blog.cloudflare.com/pq-is-still-safe/) · 2026-12-01
