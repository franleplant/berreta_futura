# Clarifying Software Factories

By Logan Thorneloe · aiforswes.com

*How software factories prevent AI slop*

**tl;dr:** Software factories are agent systems that write systems (software).

Even the most talented and AI-skeptic engineers I know don't really use an IDE anymore. All planning, writing, reviewing, and editing of code happens in agent harnesses like Antigravity. AI writes code so much faster than we do (even with just tab autocomplete) that the velocity gain from an agentic-first process is too big to pass up.

However, it’s incredibly difficult to get agents to write good code consistently. LLMs have specific tendencies that make it difficult for them to understand and write code that won’t introduce debt into a system (see [Intent Debt and the Future of Work](https://www.aiforswes.com/p/intent-debt-and-the-future-of-work)). Software engineering has always been about understanding how this happens and writing code to ensure it doesn’t.

Software factories are systems designed to make it easy for engineers to input this knowledge into an LLM’s code-writing process. The idea is to use years’ worth of understanding of the engineering process to design a system that enables AI to take instructions and reliably output good code according to the user's definition of what good code is.

The goal of a software factory is *not* simply to enable AI to write all code. That’s inevitable. The goal of a software factory is to ensure we maintain good software engineering practices when doing so. If your factory is creating more AI slop, you’ve created a bad one.

Taking the time to set up *your* software factory is important. I liken this to how developers used to configure their IDE before agentic coding took off. That upfront work paid back an order of magnitude across the software development process.

The truth about software engineering is that it’s become about building systems that build systems. If you want to set up a good software factory, consider the principles below.

## What the factory should contain

The factory should contain all information the agent needs to work on your code. This means all skills, workflows, tools, sources of information, artifacts (documents, tickets), and anything else needed to understand the purpose of the code you’re writing and the technical design of it.

![](media/001.jpg)

*A software factory feeds short skills, repeatable workflows, and intent artifacts on demand to a coding agent, keeping PR ownership on the author while a feedback loop adds missing context and prunes stale rules.*

All skills and workflows should be developed using progressive disclosure. You specifically don’t want your agent loading in skills it doesn’t need and filling its context. From my experience, most engineering factories require a lot of skills to adapt to different workstreams, codebases, and applications. Thus, skills should be separated as much as possible ([write short skills](https://www.aiforswes.com/p/writing-skills-for-long-running-agents)) and only loaded into the agent's context when needed.

Workflows are incredibly important for capturing the repetitive work an agent does. In software engineering, there are repetitive tasks your agent will tackle for you. The agent will likely find optimal ways of approaching problems within the space as you work with it and give it feedback. Creating workflows for agents to follow helps minimize the variance in how it approaches tasks and optimizes the benefits of agents (non-deterministic problem solving) while also minimizing the downsides (unchecked non-determinism on settled, repeatable steps).

Your factory should also inform your agent of the artifacts that are available to it and how to interface with them. Artifacts are key for agents to understand important concepts outside of the code-writing process that are critical to software design. Artifacts are a great way to capture the intent of work and allow agents to avoid the trap of intent debt.

Importantly, your agent should be instructed on how it can contribute to artifact creation and editing. One of the worst things your agent can do is sloppify artifacts. While sloppy code is easy to fix, sifting through sloppy artifacts is much more difficult and prone to losing information necessary for the development process.

## The factory should improve itself

Software factories shouldn’t be stagnant. Developing a software factory is not a one-and-done process, but something that is continually refined over time. The startup cost is much higher than the continual maintenance if done correctly, but a software factory must be tuned over time.

The biggest reason for this is missing critical information for the agent that comes up when using the factory to write code. This information can then be fed back to the agent to improve the factory and make sure the necessary information isn’t missing on subsequent runs.

This is also important because models change over time. Your agent will behave differently as models are swapped in and out and flaws within your factory will be revealed. Many of these flaws will simply be due to how a different model or harness reads and understands information. The flip side is instruction bloat and stale rules. Guardrails written to work around an older model’s quirks can stick around, fill up context, and hold a newer model back, so improving your factory means pruning outdated rules just as much as adding new ones.

My favorite thing to do within my own factories is setting up a process for the agent to identify incorrect assumptions, inefficiencies, or just simply things that can be improved for a future run to make the factory more autonomous.

In more complex agentic systems, it's best to have a separate agent that can look at trajectories and logs, analyze them, and make suggestions. In personal software factories, I find it best (and most efficient from a cost standpoint) to simply bake in instructions for the agent to look back on conversations after a change has been made and suggest improvements to the user.

You also need to make sure the agent understands it doesn’t *have* to make changes. LLMs are incredibly eager to do things even when nothing needs to be done. Without that rule, I’ve gotten a lot of nonsensical factory improvement suggestions.

## The social contract remains the same

The most important thing to understand about software factories is they should not fundamentally change the software development social contract. Even with your factory making your changes, you’re still responsible for the common courtesy of software development such as ensuring your code is ready for review before it goes out, making PRs easy on reviewers, and ensuring AI-created changes are necessary and important.

The volume of code produced by software factories will necessitate some change in the code review process, but that change shouldn’t be shifting the burden of code review from the author to the reviewer. An author should still stake their reputation on the code a factory puts out.

This is another reason to develop your software factory, as it should be able to contribute to the code review process to make the volume manageable. In my experience, this has been much more difficult than getting a factory to work well for writing code.

Hopefully this clarifies the software factory a bit more. I’m always open to any tips you might have for creating a more productive software factory.

**Thanks for reading!**

**Always be (machine) learning,**

**Logan**

## Further reading

If you want to go deeper on software factories, skills, and intent debt, here are a few resources worth reading.

- [Intent Debt and the Future of Work](https://www.aiforswes.com/p/intent-debt-and-the-future-of-work)
- [Writing Skills for Long-Running Agents](https://www.aiforswes.com/p/writing-skills-for-long-running-agents)
