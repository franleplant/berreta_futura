# Subagents and multi-agent systems

When to delegate to a subagent, when to keep one agent loop and how teams coordinate work across several context windows.

[Reading guide](https://berreta.franleplant.com/guides/subagents/)

## [What is a subagent?](https://berreta.franleplant.com/guides/subagents/#isolation)

A subagent is an agent given a smaller job by another agent. It can work in its own context window and return a result. For example, a coding agent can ask a subagent to trace a call through a large repository and report only the relevant files. The main session keeps room for the design decision.

- [How and when to use subagents in Claude Code](https://berreta.franleplant.com/018/how-and-when-to-use-subagents-in-claude-code/) · [Markdown](https://berreta.franleplant.com/018/how-and-when-to-use-subagents-in-claude-code/index.md)
- [Multiagent orchestration](https://berreta.franleplant.com/022/multiagent-orchestration/) · [Markdown](https://berreta.franleplant.com/022/multiagent-orchestration/index.md)

## [When is a single agent enough?](https://berreta.franleplant.com/guides/subagents/#tradeoffs)

Keep the work together when each step needs the reasoning from the last. A handoff adds latency and can drop context. Independent investigations or a separate check of a proposed change are better candidates for delegation. Measure quality, elapsed time and cost on the same tasks before choosing a design.

- [Building agents: When to fold subagents into your main agent loop](https://berreta.franleplant.com/018/building-agents-when-to-fold-subagents-into-your/) · [Markdown](https://berreta.franleplant.com/018/building-agents-when-to-fold-subagents-into-your/index.md)
- [Agent State Machines: Building Deterministic Scaffolding for Agents](https://berreta.franleplant.com/020/agent-state-machines-building-deterministic-scaf/) · [Markdown](https://berreta.franleplant.com/020/agent-state-machines-building-deterministic-scaf/index.md)

## [How does a swarm divide the work?](https://berreta.franleplant.com/guides/subagents/#coordination)

An orchestrator can assign a fixed task to each worker and collect the answers. In a swarm, peers can also share discoveries as they work and change what they investigate next. Either arrangement needs a way to decide when the result is ready for a person to review. A growing queue of finished changes is a useful sign that review needs attention.

- [What Are Agent Swarms?](https://berreta.franleplant.com/024/what-are-agent-swarms/) · [Markdown](https://berreta.franleplant.com/024/what-are-agent-swarms/index.md)
- [Building a software factory around human attention](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/) · [Markdown](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/index.md)
