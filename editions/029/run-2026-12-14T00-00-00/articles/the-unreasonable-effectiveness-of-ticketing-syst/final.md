---
source_ids:
- the-unreasonable-effectiveness-of-ticketing-syst-55abc20e
content_mode: article
label: ARTICLE
---

Ticketing systems may sound boring and legacy, but they are a fantastic way for humans and agents to communicate, with each other and among themselves. They solve some of the hardest agent engineering problems today: evals/specs, long-horizon state, and async human-in-the-loop. The useful question is who creates the tickets and who does them.

## Why tickets

Communication is the hardest part of both human companies and working with agents. Ticketing systems were derived to help humans communicate inside companies, so it stands to reason they are a good source of inspiration for agents. Tools like Linear and Jira, IT help desks and customer support queues let you organize long-running projects, say exactly what work needs doing, and see what has been done and by whom.

## Humans create tickets, agents do them

This section draws on a conversation with Ali Ghodsi of Databricks. Enterprises run on bespoke internal processes that are ripe for agentic disruption, though it's not obvious how best to drive impact there. The key is a ticketing system: "If you want to automate something, create a ticket for it, and then close it when it's done."

Customer support is the obvious example working well right now, partly because the ticketing systems already existed. You don't need one already in place, though; you can just create one. Closed tickets make outcomes easy to measure and relate to ROI, and they give you a metric to hill climb your agent against.

## Agents create tickets, humans do them

This draws on our internal GTM engineering team. Our GTM agent helps sellers do outbound, respond to inbound and stay on top of accounts. It is proactive and persistent but not truly autonomous: we still want a human in the loop for sensitive actions like sending emails or LinkedIn messages. Because it runs in the background, it needs a way to ask for help or approval. Each rep has a dashboard showing every task the agent is blocked on them for.

## Agents create tickets, agents do them

This draws on a fireside chat with Eno Reyes of Factory. In Factory's workstreams, agents drive long-running, autonomous goals, often by spawning subagents. Tracking all that work in context would not work well, so Factory gave the agents their own ticketing system. As they progress, agents create tickets for themselves or their subagents, mainly for the agentic system rather than for humans.

## Comparison

|   | Human → Agent | Agent → Human | Agent → Agent |
| --- | --- | --- | --- |
| Communicates | Task scope and "done" | Blockers and approvals | Work breakdown |
| Best for | Many similar, independent, verifiable tasks | Proactive, always-on agents needing approval | Long-horizon, autonomous goals |
| Solves | Evals/specs | Async HITL | Long-horizon state, agent-to-agent communication |
| Example | Customer support | LangChain GTM Agent | Factory Workstreams |

## Conclusion

These modes are not set in stone. Our GTM agent team wants to move toward a world where, after the human does the first few tasks, the agent learns from there and starts completing its own tickets, moving into the agent-to-agent world. The hardest part of agent engineering is just communication, and ticketing systems are a great way to solve it.
