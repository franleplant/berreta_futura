# How to define software factories as code

By Zach Lloyd

One of the trickier parts of factory engineering is architecting and iterating on the right “flow” of work through the factory. On one end of the spectrum you might define a rigid “if this, then that” style graph to move work from triage to spec to implement to review, and so on. On the other hand, you might believe all work should be dynamically orchestrated without any rigid flows, taking advantage of an agent’s intelligence to guide work along.

In [Warp Factories](https://warp.dev/factories), we saw merits and downsides to both approaches, and decided to introduce the  concept of [Factory Blueprints](https://docs.warp.dev/factories/blueprints/) that falls somewhere in between. A blueprint superficially looks like a work graph, but is actually much more flexible. It defines in code a set of “stages” where work happens (e.g. triage, spec, design, review, and so on), along with “rules” for transitioning between those stages, and explicit “human gates” for looping in folks at the right time, whether within or between a stage.

Like the rigid approach of a deterministic graph, a factory engineer can declare their factory flow with a formal structure. That gives you the power to describe things like “for large projects, there should always be a design phase that creates a Figma mock” or “for changes that touch the database schema, a spec must first be reviewed by someone from the infra team.”

Note that these are semantic rules, subject to interpretation by an agent, as opposed to what you might see in a tool like Zapier, where they are mechanistic triggers and actions. For a Factory Blueprint, both the triggers and actions are agentic by default, meaning they ultimately boil down to an agent prompt (tbd if we also will add more deterministic ones, but agentic is much more powerful).

## How blueprints work

Concretely, a Factory Blueprint has a yaml schema consisting of

- **Stages:** what exact work is being done by an agent at a particular station in the factory (e.g. how does code review work? What does triage look like?)
- **Transitions:** when to move from one stage to another, defined with jev-style classifier rules (e.g. “move directly from triage to implementation when the issue is simple and unambiguous”)
- **Gates:** when to block on an approval from an external source (e.g. a human teammate), again defined in semantic terms

![A simple 4 stage software factory with transitions between triage, spec, and implementation.](media/001.jpg)

````markdown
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
      - stage: handoff
        when: For simple or unclear asks, respond directly.
  spec:
    prompt: 'Work with the requester to draft a spec document...'
    worker: builder-agent
    to:
      - stage: implement
        when: The requester approved the spec.
      - stage: spec
        when: The requester gave feedback on the spec. Keep revising.
  implement:
    worker: builder-agent
    prompt: 'Implement the ask, using the spec document if one is provided...'
    to: handoff
  handoff:
    prompt: Respond with the result and any relevant pull requests or artifacts.
    worker: foreman-agent
    to: end

```
````

No matter where work enters the factory – Slack, Jira, MCP, automation, etc. – the foreman agent guides it along using the blueprint. However, and this is important, if the foreman decides that something outside of the blueprint is the best next step, it is free to use its intelligence to do what it deems best.

In practice, this typically happens when the prompt for putting work into the factory contains some explicit instruction – e.g. “for this task, I want to skip triage and just build a simple prototype outside of our main repo.” We intentionally wanted to preserve flexibility for this sort of case. That means that in the degenerate case of an “empty” blueprint, it functions as a pure dynamic orchestrator, if that’s the approach you prefer.

Also, stages are explicitly **not** modeled as subagents. The flow of the work is intentionally decoupled from where the work runs and what model it uses; sandbox and model are defined in a separate object called a “worker.” This means you can have multiple stages within a single context window or choose to separate them across subagents. There are pros and cons to each approach, and it’s worth testing on your own setup using a benchmark.

Also, the fact that a benchmark has explicit stages does not preclude an agent from deciding to use subagents on its own within a stage. The stage itself describes what work the agent is supposed to do, and if the stage agent decides that work is parallelizable and best accomplished with subagents, it is free to launch them as it sees fit. For example, your implementation stage agent might decide that it can parallelize client and server implementations and do that with no explicit sub-stage definition. All in all, it’s very flexible and customizable.

## Why blueprints

You might wonder why it’s worth having any level of structure like a blueprint at all, and instead just encode the factory flow in a series of skills and prompts. Initially this was our approach, but it created a couple of problems.

First, it was hard to understand from prompts alone how the different stages of factory work interplayed. Without a formal description of the flow, you had to read large prompt blocks and try to piece together how work moved. It also made it hard to adjust the flow because you needed to find where the flow was defined across different prose blocks, potentially in different skill files, etc., and adjust them all together in a consistent way.

The second issue was that folks using the factory wanted to understand how well the flow was working. They wanted metrics on throughput and bottlenecks and a live view of how work was progressing, so they could tune the factory to become more efficient. They wanted human gates to control sensitive changes. They wanted the ability to systematically measure and test different explicit flows.

Adding a syntactic layer for the flow solved these issues. It allowed us to visually represent the factory workflow, making it much easier to understand and iterate on. It also allows for showing exactly which factory tasks are at which stage, where work is piling up, and so on. It makes it much easier to make sure that the flow was consistent and clear much more easily than if it was all prompts. And finally, it allows for defining explicit points where an agent knows to loop in a human, whether at a stage transition or within a stage.

One final benefit that is upcoming is the ability to create “base” blueprint templates for sharing coding agent workflows across teams and organizations. These allow platform teams to define base workflows according to best practices they have discovered and have teams then extend those workflows for their own specific projects. That allows platform teams to propagate best practices around models, harness, skills, etc across an entire organization, and keep those updated as models and context change.

![Live blueprint of work flowing through the factory, with a queue of work items at the “triage” stage.](media/002.jpg)

You can [click around our demo factory](https://demo.warp.dev) to see how this blueprint is configured, and how it connects to metric dashboards, benchmarking, and self-improvement.
