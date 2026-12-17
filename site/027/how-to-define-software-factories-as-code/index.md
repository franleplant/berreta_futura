# How to define software factories as code

Berreta Futura · 2026-12-06 · ARTICLE · Zach Lloyd

[Article](https://berreta.franleplant.com/027/how-to-define-software-factories-as-code/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

- [How blueprints work](https://berreta.franleplant.com/027/how-to-define-software-factories-as-code/#section-how-blueprints-work)
- [Why blueprints](https://berreta.franleplant.com/027/how-to-define-software-factories-as-code/#section-why-blueprints)

A software factory needs a flow of work, and there are two extremes: a rigid "if this, then that" graph, or dynamic orchestration where the agent guides everything. In Warp Factories, we saw merits and downsides to both, so we introduced Factory Blueprints, which fall somewhere in between. A blueprint defines stages, transitions, and human gates in code, but its rules are semantic, interpreted by an agent, not mechanistic triggers. The foreman agent follows the blueprint, yet it's free to leave it when it judges something else is the best next step. We added this structure because prompts alone made the flow hard to read, hard to change, and hard to measure.

## How blueprints work

A blueprint is a yaml schema with three parts:

- **Stages:** what work an agent does at each station (triage, spec, review, and so on).
- **Transitions:** when to move between stages, written as rules like "move directly from triage to implementation when the issue is simple and unambiguous."
- **Gates:** when to block on approval from an external source, such as a human teammate, also in semantic terms.

```yaml
stages:
  triage:
    prompt: 'Research and assess the scope of the task...'
    worker: builder-agent
    to:
      - stage: spec
        when: A spec is needed, or the requester asked for one.
      - stage: implement
        when: This is a well-defined change, no spec needed.
```

This lets you state rules like "for changes that touch the database schema, a spec must first be reviewed by someone from the infra team." Triggers and actions are agentic by default; it's tbd whether we'll also add deterministic ones, but agentic is much more powerful.

Wherever work enters, whether Slack, Jira, MCP, or automation, the foreman agent guides it by the blueprint. If the request carries an explicit instruction, such as skipping triage to build a quick prototype outside the main repo, the foreman can follow it. An empty blueprint, then, is a pure dynamic orchestrator.

Stages are not subagents. Sandbox and model live in a separate object called a worker, so several stages can share one context window or run apart. There are pros and cons to each, and it's worth benchmarking on your own setup. Within a stage, an agent may still launch subagents if it decides the work is parallelizable.

## Why blueprints

We first encoded the flow in skills and prompts. That caused two problems. The flow was scattered across prose blocks, possibly in different skill files, so it was hard to understand and hard to change consistently. And people wanted metrics on throughput and bottlenecks, a live view of progress, human gates for sensitive changes, and a way to test different flows systematically.

A syntactic layer solved these. The workflow can be shown visually, with each task's stage and where work is piling up. Flows stay consistent, and agents know explicitly where to loop in a human.

Upcoming are base blueprint templates, which let platform teams define best-practice workflows that other teams extend for their own projects.

Figure · [A simple 4 stage software factory with transitions between triage, spec, and implementation.](https://berreta.franleplant.com/027/how-to-define-software-factories-as-code/#figure-figure-1)

Figure · [Live blueprint of work flowing through the factory, with a queue of work items at the “triage” stage.](https://berreta.franleplant.com/027/how-to-define-software-factories-as-code/#figure-figure-2)

## Original sources

- [How to define software factories as code](https://x.com/zachlloydtweets/article/2127823010287563127) · 2026-12-01
