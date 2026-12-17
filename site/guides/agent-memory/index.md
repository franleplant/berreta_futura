# AI agent memory

How agents remember across sessions, where summaries lose evidence and when a searchable history beats a notebook.

[Reading guide](https://berreta.franleplant.com/guides/agent-memory/)

## [What survives a new session?](https://berreta.franleplant.com/guides/agent-memory/#storage)

An agent can reuse a correction from yesterday if the system recorded it and makes it available today. A short note can carry a standing preference into every session. For a question about who changed a decision, the original exchange can be more useful. Devin and Claude both revisit past sessions to improve the notes they keep.

- [The components of agent memory](https://berreta.franleplant.com/020/the-components-of-agent-memory/) · [Markdown](https://berreta.franleplant.com/020/the-components-of-agent-memory/index.md)
- [Memory and dreaming: how Devin learns from working with you](https://berreta.franleplant.com/014/memory-and-dreaming-how-devin-learns-from-workin/) · [Markdown](https://berreta.franleplant.com/014/memory-and-dreaming-how-devin-learns-from-workin/index.md)

## [When is a searchable log better than a summary?](https://berreta.franleplant.com/guides/agent-memory/#retrieval)

A summary commits to what matters before the next question arrives. A searchable log lets the agent make that choice later. In one experiment, SQL and full-text search over an immutable event log matched or beat specialized memory systems on the benchmarks tested. Search has a blind spot too. A query for a particular phrase can miss a note that uses different words.

- [The bitter lesson for agent memory](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/) · [Markdown](https://berreta.franleplant.com/027/the-bitter-lesson-for-agent-memory/index.md)
- [I Reverse Engineered Grok Bot's Memory System, and Here's What I Found](https://berreta.franleplant.com/020/i-reverse-engineered-grok-bot-s-memory-system-an/) · [Markdown](https://berreta.franleplant.com/020/i-reverse-engineered-grok-bot-s-memory-system-an/index.md)

## [How do you turn session history into a team reference?](https://berreta.franleplant.com/guides/agent-memory/#teams)

Keep the evidence behind each answer. A teammate investigating a design decision needs the original constraint, the alternatives and a way to tell whether the choice still holds. Recall grew from a way to look up another coding session into a shared team resource. The LLM wiki pattern shows how to organize that material around subjects.

- [Recall: how a skill became our company brain](https://berreta.franleplant.com/020/recall-how-a-skill-became-our-company-brain/) · [Markdown](https://berreta.franleplant.com/020/recall-how-a-skill-became-our-company-brain/index.md)
- [llm-wiki](https://berreta.franleplant.com/011/llm-wiki/) · [Markdown](https://berreta.franleplant.com/011/llm-wiki/index.md)
