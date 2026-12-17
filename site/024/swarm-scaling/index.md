# Swarm Scaling

Berreta Futura · 2026-11-30 · BRIEF · Toby Ord

[Article](https://berreta.franleplant.com/024/swarm-scaling/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

Adding agents to a swarm buys capability much as adding people does for human teams: N agents get as much done as one agent working N^λ times as long. OpenAI didn’t run swarms of different sizes at the same chain-of-thought length, so I simulated it from charts in their GPT 5.6 Sol launch post. Claude Opus 5’s regressions gave λ = 0.68 for BrowseComp, 0.57 for SEC-Bench Pro and 0.48 for Terminal-Bench. The value depends on the task, and may change at larger scales.

A 10x larger swarm gets only as much as giving one agent 3x to 5x more tokens. To match a 100x scale-up for one agent, the swarm must grow 900x to 15,000x. The main reason to use swarms is speed. Four agents needed about twice the total tokens but half as many per agent, so in theory they finish in half the time; sixteen, in about a quarter of the time for 4x the cost. In reality the speedups aren’t quite this good, but they are substantial. Swarms buy time with compute.

λ is also a key parameter in models of recursive self-improvement, where higher values make an intelligence explosion more likely. These values sit almost exactly where the AI Futures Model (0.5) and Tom Davidson and Tom Houlden (0.6) put it. I’d hoped λ for AI agents would be lower, but that appears to not be the case. People should keep tracking it, especially as new orchestration methods raise λ for a given type of task.

## Original sources

- [Swarm Scaling](https://www.tobyord.com/writing/swarm-scaling) · 2026-09-21
