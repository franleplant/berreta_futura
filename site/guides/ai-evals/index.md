# AI evaluations

How to build an eval for an AI agent, score repeated runs and tell whether a change improves real tasks.

[Reading guide](https://berreta.franleplant.com/guides/ai-evals/)

## [What belongs in an agent evaluation?](https://berreta.franleplant.com/guides/ai-evals/#cases)

An eval pairs a realistic task with a way to judge the outcome. For a scheduling agent, check the calendar after the run. Was the meeting created at the right time, with the right guests, exactly once? A fluent confirmation message alone cannot establish that. Record both the intended result and the side effects that must never happen.

- [Evals: how to know whether an AI system actually works](https://berreta.franleplant.com/013/evals-how-to-know-whether-an-ai-system-actually/) · [Markdown](https://berreta.franleplant.com/013/evals-how-to-know-whether-an-ai-system-actually/index.md)
- [Agents are users, so your software needs evals](https://berreta.franleplant.com/023/agents-are-users-so-your-software-needs-evals/) · [Markdown](https://berreta.franleplant.com/023/agents-are-users-so-your-software-needs-evals/index.md)

## [How do you compare two versions of an agent?](https://berreta.franleplant.com/guides/ai-evals/#scoring)

Run both versions on the same cases, repeat each case and compare success rates. Use a program to score outcomes you can verify directly. Keep traces so you can inspect failures, and reserve a separate set of tasks for the final comparison. Otherwise, tuning can reward changes that only help on familiar examples.

- [Eval-driven development: how to choose model, retrieval, and design by testing instead of guessing](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/) · [Markdown](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/index.md)
- [Automating eval design and hillclimbing with Claude](https://berreta.franleplant.com/012/automating-eval-design-and-hillclimbing-with-cla/) · [Markdown](https://berreta.franleplant.com/012/automating-eval-design-and-hillclimbing-with-cla/index.md)

## [What should you monitor after release?](https://berreta.franleplant.com/guides/ai-evals/#drift)

Keep a stable set of probes and repeat them over time. A shift in the answers can flag a change in behavior even when the model name stays the same. Look at real sessions too. Uber tests shared skills in clean environments and collects failure reports from the agents using them.

- [The Big Five (OCEAN) framework for catching silent drift in agents](https://berreta.franleplant.com/029/the-big-five-ocean-framework-for-catching-silent/) · [Markdown](https://berreta.franleplant.com/029/the-big-five-ocean-framework-for-catching-silent/index.md)
- [How Uber Evals 1 Million Agent Skill Invocations a Month](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/) · [Markdown](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/index.md)
