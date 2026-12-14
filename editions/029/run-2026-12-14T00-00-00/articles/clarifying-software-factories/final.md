---
source_ids:
- clarifying-software-factories-d7b60e83
content_mode: article
label: ARTICLE
---

Software factories are agent systems that write software. AI writing all code is inevitable; a factory's job is to keep good engineering practice while it does. If your factory is creating more AI slop, you've created a bad one. Software engineering has become about building systems that build systems.

## What the factory contains

Even the most talented and AI-skeptic engineers I know don't really use an IDE anymore. But it's incredibly difficult to get agents to write good code consistently. A factory lets engineers put years of engineering understanding into the agent's process, so it reliably outputs good code by the user's definition of good. Setting one up is like configuring your IDE used to be: upfront work that paid back an order of magnitude.

It should hold everything the agent needs: skills, workflows, tools, sources of information, and artifacts such as documents and tickets.

- **Skills:** short, separate, and loaded only when needed. From my experience, most engineering factories require a lot of them.
- **Workflows:** they capture repetitive work, keeping the agent's non-determinism for problem solving and off settled, repeatable steps.
- **Artifacts:** they capture intent and help agents avoid intent debt. Tell the agent how it may create and edit them. Sloppy code is easy to fix; sloppy artifacts are much harder to sift through and lose information.

## The factory should improve itself

A factory is refined over time. The startup cost is much higher than the maintenance, if done correctly. Using it reveals missing information, which you feed back. Models change too, and a new model exposes flaws. Guardrails written for an older model's quirks fill context and hold a newer one back, so improving means pruning as much as adding.

In complex systems, a separate agent can analyze trajectories and logs. In personal factories, I find it best and cheapest to have the agent look back after a change and suggest improvements. It must know it doesn't *have* to change anything. LLMs are eager, and without that rule I've gotten a lot of nonsensical suggestions.

## The social contract remains the same

You're still responsible for making sure code is ready for review, making PRs easy on reviewers, and ensuring AI-created changes are necessary. Volume will force some change in review, but not a shift of the burden from author to reviewer. An author should still stake their reputation on what the factory puts out. A factory should help with review too; in my experience, that has been much harder than getting it to write code.
