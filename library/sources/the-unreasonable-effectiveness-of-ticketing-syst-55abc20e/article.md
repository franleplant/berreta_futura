# The unreasonable effectiveness of ticketing systems for agents

By Harrison Chase

Ticketing systems may sound boring and legacy - but they are actually a fantastic way for human-to-agent and agent-to-agent communication. They solve some of the hardest [agent engineering](https://blog.langchain.com/agent-engineering-a-new-discipline/) problems today - evals/specs, long-horizon state, async human-in-the-loop.

Communication is the hardest part of both human companies and working with agents. Ticketing systems were derived to assist with human communication inside of companies, so it stands to reason that they are a good source of inspiration for agent communication.

When thinking of using a ticketing system, you can break it down into who is creating the tickets and who is doing the tickets.

![](media/001.jpg)

## Humans create tickets, humans do tickets

Standard ticketing systems today - think [Linear](https://linear.app/), [Jira](https://www.atlassian.com/software/jira), IT help desks, customer support.

![Screenshot of Linear, a popular human ticketing system](media/002.jpg)

These emerged in popularity because they are a great way to organize, communicate, and track work. They provide a clear sense of what needs to be done, and what as been done:

- You can use this to organize long-running projects.
- You can use this to communicate to other what exact pieces of work need to be done.
- You can look at the results of done tickets to determine what work has been (and by whom).

## Humans create tickets, agents do tickets

A lot my thoughts in this section are informed from a conversation with [Ali Ghodsi](https://x.com/alighodsi) from [Databricks](https://www.databricks.com/) about how to get enterprises to adopt AI.

Enterprises are powered by many internal process. These processes are often bespoke to that enterprise, and also ripe for agentic disruption. Still, it not obvious how to best drive impact with agents there.

The key lies in creating a ticketing system. “If you want to automate something, create a ticket for it, and then close it when its done”.

*What type of agents does this work best for? This system of human creating tickets, agents doing tickets works best when you have many similar, independent tasks that are easy for humans to enumerate and verify.*

Customer support is the obvious example of where this working well right now. That is in part because these ticketing systems already existing for customer support, so its easy to just plug agents in there. But you don’t need to have had an existing ticketing system to make this work for agents - you can just create one!


This works for some of the same reason human ticketing systems work - it makes it easy to determine what work has been done. This makes it easy to measure outcomes and relate it ROI. It also provides a metric to hill climb your agent against.

This helps enterprises solve one of the hardest agent engineering problems - [evals](https://blog.langchain.com/how-we-build-evals-for-deep-agents/)/specs.

## Agents create tickets, humans do tickets

A lot of my thoughts in this section are informed by talking to our internal GTM engineering team.

We have a [GTM agent](https://blog.langchain.com/how-we-built-langchains-gtm-agent/) internally. It helps sellers do outbound, respond to inbound, stay on top of accounts, and more.

It is a proactive, persistent agents - but not truly autonomous. We still want a human in the loop component for sensitive or important actions like sending emails or sending LinkedIn messages.

Since the agent is always on, running in the background - it needs a way to communicate the help or approvals it needs from humans. We use a ticketing system for this! Each rep has a dashboard where they can see all the tasks the agent is blocked on them for.

![Screenshot of our GTM Agent task board](media/004.png)

*What type of agents does this work best for? This system of agents creating tickets, humans doing tickets works best when you have a proactive, always-on agent that is doing a bunch of work but needs human help or approval for certain actions.*

This works for some of the same reason human ticketing systems work - they help communicate the exact pieces of work that need to be done.

This solves one of the hardest agent engineering problems - [async human-in-the-loop](https://blog.langchain.com/introducing-ambient-agents/).

## Agents create tickets, agents do tickets

A lot of my thoughts in this section are inspired by a fireside chat I did with [Eno Reyes](https://x.com/EnoReyes) of [Factory](https://factory.ai/).

Factory recently launched a new feature - [workstreams](https://docs.factory.com/workstreams/overview). In workstreams, agents drive long running, autonomous goals, often by spawning [subagents](https://blog.langchain.com/running-subagents-in-the-background/). They need a way to organize and keep track of all the work they and their subagents are doing - just doing it in context would not work well.

![Screenshot of Factory's workstream feature](media/005.jpg)

To solve this, Factory gave the agents their own ticketing system. As agents progress, they create tickets for themselves - or for their subagents. These are mainly just for the agentic system (not for humans) - to track different pieces of work, to break things down.

*What type of agents does this work best for? This system of agents creating tickets, agents doing tickets works best when you have an autonomous, long-horizon agent (that often can spawn its own subagents).*

This works for some of the same reason human ticketing systems work - they help the agent and its subagents remain focused and organized on large bodies of work.

This solves two of the hardest agent engineering problems - long-horizon state and agent-to-agent communication.

## Comparison

|   | Human -> Agent | Agent -> Human | Agent -> Agent |
| --- | --- | --- | --- |
| Communicates | Task scope and "done" | Blockers and approvals | Work breakdown |
| Best for | Similar, verifiable tasks | Proactive agents needing approval | Long-horizon, autonomous goals |
| Solves | Evals/specs | Async HITL | Long-horizon state |
| Example | Customer Support | LangChain GTM Agent | Factory Workstreams |


## Conclusion

Ticketing systems are unreasonably effective as form of communication for agents, and can be used in several different ways. These ways are also not set in stone - they are fluid. For example, our GTM agent teams wants to move towards a world where after the human does the first few tasks for the agent, the agent learns from there and can start completing it’s own tickets, moving it into the agent-to-agent world.

The hardest part of agent engineering is just communication, and ticketing systems are a great way to solve it!
