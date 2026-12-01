---
source_ids:
- finding-faster-quantum-algorithms-with-agents-an-3ffa5c39
content_mode: brief
label: BRIEF
---

We used teams of Gemini 4 agents to improve well-known quantum algorithms, and the agents proved each result in Lean, a formal theorem prover. We cannot test such circuits on classical computers or today's small quantum processors, so we have to prove that they work mathematically. Independent teams sought improvements, entered verified ideas in a shared notebook, and every four hours met at a virtual conference to trade and debate them. As the ideas improved, the cost gradually fell.

For a circuit used in inertial confinement fusion, the agents cut computing cost by 11.8× and memory from 5,650 to 4,338 error-corrected qubits. For Cytochrome P450, an enzyme that breaks down most human medicines, they found a 2.5× improvement and lowered memory from 481 to 333 qubits. Running these algorithms in scientific simulations would still demand more resources than the first error-corrected quantum computers are likely to provide, but these improvements are significant.

We are open-sourcing our Lean library, problem specifications and verified solutions. The same approach could also accelerate other quantum computing research, and scientific discovery more broadly.
