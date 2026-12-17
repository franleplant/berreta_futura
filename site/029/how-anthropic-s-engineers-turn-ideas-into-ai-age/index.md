# How Anthropic’s engineers turn ideas into AI agents

Berreta Futura · 2026-12-14 · ARTICLE · Abby Sticha

[Article](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [Prioritize](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#section-prioritize)
- [Discover and design](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#section-discover-and-design)
- [Build, evaluate, and prove it in production](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#section-build-evaluate-and-prove-it-in-production)
- [Go live](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#section-go-live)
- [Sustain](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#section-sustain)

Today, an enterprise team can build a working agent prototype in days. In our experience, getting it into production takes much longer, especially in regulated industries, and most of that time goes to the work around the agent: access to systems, time from subject matter experts, and sign-off from risk and compliance. Our forward deployed engineers run a process of five phases and 13 steps so teams can anticipate those steps: prioritize the use case, discover and design, build and prove it in production, go live, and sustain. The build itself is rarely the long pole. Teams shorten it by checking technical readiness before kickoff, naming SMEs with time actually allocated, and agreeing acceptance criteria with the approvers up front.

## Prioritize

A company first needs a clear ambition: how far and how fast it wants to go. Most enterprises we work with have tens to hundreds of proposed use cases. We put each through two checkpoints.

**Is it agent-shaped?** Rule out other solutions first:

- An existing Claude product
- An ML model for prediction
- An OR solver for optimization
- Plain code for deterministic workflows
- A single API call for one-pass classification or summarization

Judge the process step by step. A common failure is building an agent for work that turns out to be fully deterministic once someone writes the rules down.

Then check the technical shape: multiple steps and systems, judgment, a written SOP, checkable output, and a trigger, inputs, and "done" you can each name in one sentence. Then check the commercial shape: measurable value, enough volume, a tolerable error mode, layered controls, and durability beyond the next models.

**Is it ready to build?** You need:

- Named systems with confirmed credentials, and a test environment that mirrors production
- SOPs and known edge cases
- Read access to live production data
- A business DRI, SMEs with weekly time, an engineer, and a sponsor
- A security review path already started

Most schedule risk sits in this list. Start access requests and reviews on day one. A use case that is agent-shaped but not ready goes to Delay.

## Discover and design

How the work is done is often not written down, or is out of date. It sits with time-constrained people. Run deep-dive sessions with SMEs and engineers, record baseline metrics, and produce an Agent Requirement Document. Start that document on day one: its gaps set the agenda for each session.

Reimagine the process before designing the agent. Write the target state at the same level of detail as the current state, so SMEs can confirm nothing has been dropped. Then design the architecture: triggers, tools, decision points, escalation paths, and sub-agents.

The platform has three parts:

- **MCP servers:** usually one per source system, with tools designed around the agent's tasks rather than mirroring every endpoint.
- **Runtime:** a sandboxed environment that handles isolation, credentials, and network access.
- **Supporting infrastructure:** container lifecycle, session state storage, and observability.

One platform per enterprise or business unit works well; a new platform for each use case does not.

Last come the acceptance criteria: accuracy targets, a short list of critical errors agreed with risk and compliance, human checkpoints, entitlements, interaction, and business metrics. Agree them in writing before the build. Adjust targets once real experiments have run, then lock them before production testing. A bar set after the results keeps moving.

## Build, evaluate, and prove it in production

Build a prototype from the SOP and the requirement document. SMEs give feedback on a prototype much faster than on a written spec.

**Evals.** Measure against a golden dataset of real cases. The closer to production, the better. The best start is a snapshot of every production system the agent reads, served through mock MCP servers. Historical cases get the build moving if live access is late, but usually create more work in shadow mode. We advise against relying on synthetic data beyond first prototypes.

A few rules hold:

- Freeze inputs as the agent sees them.
- Match production proportions.
- Keep the rationale, not just the label.
- Version and lock the set.
- Keep a held-out set.
- Agree on sensitive data handling before any data moves.

Turn the acceptance criteria into graders, weighted by what an error costs. In most regulated workflows, a missed error matters far more than a false alarm. SMEs review output and give plain-text feedback through a simple UI, rather than crafting test cases.

**Hillclimbing.** Each round has four steps:

1. Run the full set.
2. Read the traces.
3. Cluster the failures and fix the most common mode first.
4. Patch the prompt, tools, or skills, then rerun to confirm nothing regressed.

Sometimes the ground truth is wrong, not the agent. Ship versioned releases, and set a budget and a stop rule.

**Production.** Once the agent clears the bar, promote the stack to production and run a smoke test. Then run the agent in shadow mode on live cases without acting on its outputs. SMEs grade the agent and the current process on the same rubric. Get there as early as possible.

## Go live

By now the decision should be close to mechanical. The criteria were agreed at design time, and the evidence has been gathered. Two failures are still common:

- No single decision owner
- Operations that are not ready: no owner, no rollback trigger, no trained team

## Sustain

Roll out all at once, by case type, or through a time-boxed pilot. Reduce human review as agreed evidence accumulates. Define a rollback trigger specific enough for whoever is on call to act on without a meeting. Train users, and tell them that overriding the agent is expected. Training is not enough on its own, so plan for change management too.

Name an owner before go-live. The owner runs sampled QA, runs regression evals on every change (including model upgrades), and keeps the agent and the SOP in step.

The agent is one output. The others are the prioritization checkpoints, MCP servers, runtime, eval suite, acceptance criteria framework, runbooks, and a team that has been through the loop once.

Figure · [The build loop of 13 steps, with a use case moving through it and out to Sustain.](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#figure-figure-1)

Figure · [The two prioritization checkpoints: a candidate use case passes the agent-shaped checkpoint and the readiness checkpoint to Build, or routes to Delay, Redirect or Backlog](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#figure-figure-2)

Figure · [Deterministic workflow versus high-judgment agent](https://berreta.franleplant.com/029/how-anthropic-s-engineers-turn-ideas-into-ai-age/#figure-figure-3)

## Original sources

- [How Anthropic's engineers turn ideas into AI agents](https://claude.com/resources/articles/how-anthropics-engineers-turn-ideas-into-ai-agents) · 2026-12-07
