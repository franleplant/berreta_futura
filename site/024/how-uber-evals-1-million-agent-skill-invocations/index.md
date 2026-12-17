# How Uber Evals 1 Million Agent Skill Invocations a Month

Berreta Futura · 2026-11-30 · ARTICLE · Uber Engineering

[Article](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [What a skill is](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#section-what-a-skill-is)
- [Distribution](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#section-distribution)
- [Evals](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#section-evals)
- [Ablation](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#section-ablation)
- [Cost](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#section-cost)
- [Papercuts](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#section-papercuts)
- [What’s next](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#section-what-s-next)

Uber's shared skills marketplace grew from 1 skill in October 2025 to more than 5,000 in one year, and agents invoked skills more than 1 million times in one month. A skill is a Markdown file that teaches an agent one job. We keep skills in one Git repository, install them into every agent with one tool, test them in clean environments, and let agents report when a skill fails them. In a majority of the cases, skills made the session more successful and cost less. As usage grows and models improve, our focus moves from writing skills to skill quality and evaluation.

## What a skill is

A skill packages one workflow: a runbook, a team's process, or a task an expert does by hand. On disk it is a directory with a SKILL.md file (name, description, instructions) and, optionally, scripts and references. An agent loads it in three stages:

- **Always:** the name and description, about 100 tokens.
- **When the skill runs:** the body, kept under 500 lines.
- **On demand:** scripts and references.

That's why thousands of skills cost only a short description each.

## Distribution

A Git repository gives each skill an owner, a review, and a history. Skills sit in three tiers, and the bar for quality and efficiency rises with each:

- **Domain:** any team publishes after one peer approval and a CI check.
- **Core:** widely used skills, tested and maintained, with every change reviewed by the platform team.
- **Always-on:** about 100 skills on for everyone, covering pull requests, code review, tool access, data analysis, and chat.

Our CLI, aifx, installs skills into whichever agent a person starts, so an engineer who switches among Claude Code, Codex, and OpenCode keeps the same skills. It merges configuration in six layers, from company defaults down to a local override; later layers add plugins and never remove them.

We record skill use with OpenTelemetry in hooks. Events carry no prompt text and no file contents.

## Evals

A skill starts with a spec: its goal, its outputs, the tool actions required or forbidden, and the agents and models it targets. Skill Workshop compiles the SKILL.md and its test prompts from the spec, and recompiles them when a model or an agent changes.

Our guidance for an eval suite is about 5% golden cases with fixed inputs and tool mocks, 80% real prompts graded on trajectory, and 15% judged by the author. *Trajectory* means whether the agent used the right skills and tools in the right order. We run evals on remote machines, which found skills that expected certain file paths, cached documents, or OS tooling.

Evals are still part art and part science. In our experience, evals that pass 70%–90% of runs can be more useful than those that pass 100%, because a perfect score may mean the eval is missing meaningful changes in the answer. LLM-as-judge works best with a human-annotated set.

## Ablation

We replay real prompts once with a skill and once without, and a blind judge picks the better answer. We also test removing words, since as models get better, more words can reduce performance. In a majority of the cases, skills made the session more successful and cost less. The biggest wins came from skills that give the agent something it couldn't easily find or understand, such as internal documents or warehouse queries.

For the warehouse query skill, sessions without it made 13% more tool calls, had six times as many tool errors, and took 31% longer. The answer with the skill won 87% of the comparisons.

## Cost

We measure a skill's cost per invocation as the difference in session cost just before and just after the call. The number includes the model reading the skill, the turns that follow, and any other tool calls in that window. Our levers:

- **Code over LLMs.** Steps that never vary run in scripts. With more than 100 MCP tools installed, definitions took 50,000 to 70,000 tokens before the user typed anything. Moving common flows into scripts that call tools through our gateway improved success rate, latency, and cost. We now block .mcp.json files in skills and plugins.
- **A worker on a cheaper model.** Only a bounded summary returns to the main session. A tracing skill's cost per invocation fell 46%. A deployment skill showed no drop in its first week, so we measure each skill after its change.
- **Run the script at load time.** One search skill went from four turns to three, and its mean cost fell 32%.
- **Move polling out of the main session.** In our 20 highest-spend sessions, notification turns were about a third of the spend.

## Papercuts

A skill can stop working when a model, a tool, or a harness changes. An always-on skill, log-papercut, lets any agent file a report of what it tried, what it expected, what happened, and what would fix it. Agents filed thousands of papercuts in three months, and hundreds have been fixed. Among them:

- A pull request skill wrote commit messages to a shared temporary file, so two concurrent sessions changed each other's pull requests.
- A deployment skill passed epoch seconds where the API expects milliseconds.
- A configuration lookup returned a different property, with no error, when the requested key did not exist.

Human signals feed the same loop. When a maintenance pull request from Fawkes draws comments or is rejected, it becomes part of the eval set.

## What's next

The open problem is evaluating workflows that run rarely, matter a lot, and are hard to judge. We're working on A/B testing skills, compiling skills per model family, indexing traces of skill runs, recommending skills to users, and a task router that sends each request to the right agent, skills, and context.

Figure · [Figure 1: A skill folder, and when an agent loads each part of it.](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#figure-figure-1)

Figure · [Figure 4: The three tiers, what a plugin contains, and the path from pull request to release.](https://berreta.franleplant.com/024/how-uber-evals-1-million-agent-skill-invocations/#figure-figure-2)

## Original sources

- [How Uber Evals 1 Million Agent Skill Invocations a Month](https://x.com/UberEng/article/2125008806249930999) · 2026-11-23
