---
source_ids:
- building-persistent-agents-65af496f
content_mode: article
label: ARTICLE
---

Models and harnesses are now good enough to push agents past one-off tasks toward loftier goals. We call these *persistent agents*. They work toward a goal that outlasts any single run, are always-on, get better over time by learning from past runs, and work across people and the systems teams already use. Because they're more autonomous, you can't specify exact behavior without stripping that autonomy away. Instead, look at their behavior through three lenses: **designed** (a context-managing harness and reliable runtime infrastructure), **observed** (traces, evals, and agent-assisted analysis), and **governed** (deterministically enforced boundaries and permissions). LangSmith is uniquely suited to all three.

## What makes an agent persistent

**Goal-oriented.** A goal specifies an outcome instead of an action, and it's an ongoing responsibility instead of a bounded task. "Write this article" is a task. "Grow the blog's readership" is a goal, and the agent decides which tasks it needs. It's best practice to give the goal a measurable target, like 50% more readers this year, tracked through page views and shares.

The context a goal needs mostly lives in people's heads, so codifying it is iterative: the agent writes, you correct, it remembers. Actively rebuilt its agents around *motions*, one job like outbound across many accounts, so one correction carries over to every account. Goals also invite reward hacking. An agent told to rid a codebase of bugs might delete the codebase. Alignment is by no means solved, but it can be tackled through better-aligned models, observability, and governance.

**Always-on.** It is event-driven, waking on real-world events, developer schedules, or schedules it sets itself. It is highly available, reachable and steerable while background workers carry out tasks. It is proactive, scheduling its own check-ins. Self-scheduling is what sets it apart from an ambient agent. OpenClaw wakes every 30 minutes by default, reads a short checklist, stays quiet if nothing needs attention, and can rewrite the checklist that its next waking will read.

**Improves over time.** Memory is information learned over time, drawn from a seed of existing knowledge, feedback, outcomes, and discovery. When a rep edits a draft, our GTM Agent records what the edit says about that rep's style and reads those notes before the next email. Storing memory is easy, usually as files. Keeping it useful as it grows is hard. One way to manage this is *dreaming*: a scheduled background run that reads recent traces and updates memory before the next run.

**Multiplayer and multi-surface.** Every message in a session can come from a different person, so the agent has to work out which tools and credentials fit the context and the participants. GTM Agent's email tools only work in a DM; in shared channels they're switched off. Across Slack, email, and web apps, the agent's state needs to live outside every surface so work can begin in one place and continue in another.

The pillars are intertwined. A goal-oriented agent depends on being event-driven, staying aligned depends on feedback, and being multi-surface helps an agent feel always-on.

## Designed behavior

There are two parts: the **harness**, which controls how the agent behaves once it's kicked off, and the **infrastructure**, which determines how it gets kicked off and run. For persistent agents, the infrastructure is just as important as the harness. Picture a doctor and a hospital: the harness and model are the doctor; the runtime is the hospital's operations; the environment is its equipment.

**Harness (Deep Agents).** It's very good at assembling context just in time. It summarizes threads nearing the context limit, offloads large tool inputs and outputs to the filesystem, and uses progressive disclosure, showing short descriptions of tools and skills and loading the full resource only when a task calls for it. Middleware hooks into any point of the loop to add deterministic checks, or to reconfigure prompt, tools, and skills mid-thread for the current user. Async subagents keep the orchestrator available. Memory lives as files, scoped to a user, the agent, or the organization.

**Runtime (Agent Server).** APIs create threads and submit live or background runs. Built-in schedules fire runs on a cadence, or let the agent book its own follow-ups. Queues prioritize interactive chat ahead of scheduled jobs. Double texting enqueues new messages by default, or interrupts the active run. Durable execution saves progress outside the process, so work survives crashes and redeploys, retries are capped, and a run waiting for approval holds no compute. Streaming is decoupled from any single client, so you can disconnect and rejoin from any surface.

**Managed Agents** bundles both, plus channels (Slack and webhook glue handled), connections (agent-owned or user-owned credentials, with OAuth handled), declared and agent-created schedules, managed memory at agent and user layers, and sandboxes. Sandboxes split the "brain" from the "hands": a sandbox crash never wipes durable state, untrusted code stays isolated, and an auth proxy adds credentials from outside, so agent-written code can never read or leak your API keys.

## Observed behavior

Persistent agents run mostly unwatched, and their behavior shifts as memory and skills evolve. Without observing production, you can't tell whether one is improving or quietly regressing. Traces are the primary record. LangSmith lets you attach delayed outcomes days later, flatten nested runs into one timeline with Trajectory view, and search traces by behavior in plain English with AI Search, since these agents usually fail while returning a clean response.

Evals must judge the path, not only the final reply, and the same request can produce different behavior as memory changes, even without code changes. Teams combine offline evals, run against datasets of saved production failures before shipping, with online evals that score live traces. Chat answers questions about long threads; Insights groups traces into patterns and failure categories; Engine turns traces into recommendations, regression tests, and pull requests. Engine Goals points that loop at a business outcome, and its changes land in the harness.

## Governed behavior

A goal-directed agent can work around soft rules, so prompts and probabilistic guardrails alone aren't enough. Governance sets deterministic boundaries outside the prompt by answering five questions:

- **Which agents exist.** Agent Registry gives each one a permanent ID, a named owner, and separate dev, staging, and production environments. You can't govern an agent you can't see.
- **Who they act for.** On a teammate's request, the agent is limited to the overlap of what that person and the agent may do; for shared background work, it uses its own service identity. Tool Gateway and Sandboxes attach credentials only as requests leave, so neither the model nor sandboxed code sees raw secrets.
- **What they may do.** LLM Gateway controls which models an agent calls, strips sensitive data, and enforces spend caps. Tool Gateway blocks actions or requires approval. Sandboxes enforce default-deny egress.
- **How to stop them.** Spend and rate limits act as circuit breakers. Revoking a key or adding a block policy cuts access on the next call. An Agent Server kill switch interrupts every in-flight and queued run.
- **What they did.** Gateway calls are recorded alongside traces with the identity used and the policies applied. On Enterprise plans, audit logs export to tools like Splunk.

Making persistent agents reliable in production means treating designed, observed, and governed behavior as one connected system. To start fast, deploy the Persistent Agent template with Managed Agents; for full control over every layer, build with Deep Agents on Agent Server.
