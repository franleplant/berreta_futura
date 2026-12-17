# The unreasonable effectiveness of ticketing systems for agents

Berreta Futura · 2026-12-14 · KEY IDEAS · Harrison Chase

[Article](https://berreta.franleplant.com/029/the-unreasonable-effectiveness-of-ticketing-syst/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

Ticketing systems sound boring and legacy, but they are a fantastic way for humans and agents to talk to each other. Communication is the hardest part of agent engineering, as it is in human companies. Tickets were built to solve that for people, and they solve some of the hardest agent problems too: evals, long-horizon state, and async human-in-the-loop.

**When humans create tickets and agents do them, you get evals for free.** This works best for many similar, independent tasks that are easy for humans to enumerate and verify. Customer support is the obvious example, because the ticketing systems already exist. The rule is simple: "If you want to automate something, create a ticket for it, and then close it when it's done." Closed tickets show what was done, which ties outcomes to ROI and gives you a metric to hill climb your agent against.

**When agents create tickets and humans do them, you get async human-in-the-loop.** This suits a proactive, always-on agent that needs approval for sensitive actions. Our GTM agent helps sellers with outbound and inbound, but a human must approve emails and LinkedIn messages. Each rep has a dashboard showing every task the agent is blocked on them for.

**When agents create tickets and agents do them, you get long-horizon state.** This suits autonomous agents chasing long goals, often through subagents. Keeping all that work in context would not work well. Factory gave its workstreams agents their own ticketing system, so they can break work down and hand it to subagents.

**The modes are fluid.** Our GTM team wants humans to do the agent's first few tasks, then let the agent learn and close its own tickets. That moves the work from agent-to-human into agent-to-agent.

## Original sources

- [The unreasonable effectiveness of ticketing systems for agents](https://x.com/hwchase17/article/2129260263098679585) · 2026-12-05
