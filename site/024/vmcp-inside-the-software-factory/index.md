# vMCP inside the software factory

Berreta Futura · 2026-11-30 · ARTICLE · Zohar Einy

[Article](https://berreta.franleplant.com/024/vmcp-inside-the-software-factory/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [What’s inside a vMCP](https://berreta.franleplant.com/024/vmcp-inside-the-software-factory/#section-what-s-inside-a-vmcp)
- [One per job](https://berreta.franleplant.com/024/vmcp-inside-the-software-factory/#section-one-per-job)
- [Why not a gateway](https://berreta.franleplant.com/024/vmcp-inside-the-software-factory/#section-why-not-a-gateway)
- [Conclusion](https://berreta.franleplant.com/024/vmcp-inside-the-software-factory/#section-conclusion)

We just announced virtual MCP (vMCP) at PortCon. An agent that connects directly to Port's MCP gets a bunch of tools at once. The descriptions alone burn a massive amount of tokens, and the agent holds far more authority than it needs. A vMCP is a virtual endpoint that exposes only a chosen subset of the factory's tools, skills and data. We advise one per job to be done.

## What's inside a vMCP

Each vMCP gets its own URL with OAuth login. You choose which Port tools it exposes, like in a supermarket, and you can set a limit on tool usage. You can also craft virtual tools, which let you:

- rename a tool and rewrite its description, so the agent picks the right one ("create issue" exists in both Jira and Linear);
- show only the arguments the agent needs;
- lock an argument to a fixed value, such as the Slack channel to post to;
- limit an argument to allowed values, such as test or staging only. If the agent sends production, Port returns an error.

Each vMCP also comes with its own instructions, which the agent gets the moment it connects.

## One per job

As software engineers are now becoming factory engineers, the vMCP serves as a reusable element for everyone building factory lines. We advise a vMCP per JTBD: CVE patching, on-call, PRD, incident and triage, architect. I like to think of it as JTBD-MCP.

## Why not a gateway

A gateway solves a different problem: how agents talk with the outside world. We are not an AI gateway. We are a software factory platform, and by nature we expose a lot of tools to agents. So we built a first-class feature to pick which tools serve which JTBD. If you want, think of it as a domain-specific gateway native to Port's software factory.

Could you build this yourself on top of Port with a gateway like LiteLLM? Yes, it's possible. But then you're running the gateway, handling authentication, and digging deep into configs and regexes. You can't pick the parameters per blueprint, or shape the tools around your Port data.

There's also the question of ownership. In most orgs, the gateway belongs to an admin, usually security, not the factory builders. We want every team to build its own vMCP for its own agents. Today, every factory line you create in Port gets a vMCP, and any engineer can set one up for others to reuse.

## Conclusion

Whether you build in house or use a commercial platform, I recommend you follow this pattern anyway. Otherwise every agent ends up with hundreds of tools, burns a lot of tokens, picks the wrong tool more often, and has way too much authority.

Guide: [https://docs.port.io/agent-management/virtual-mcp-servers/](https://docs.port.io/agent-management/virtual-mcp-servers/)

Figure · [Before: every factory agent connects to the full Port MCP.](https://berreta.franleplant.com/024/vmcp-inside-the-software-factory/#figure-figure-1)

Figure · [After: each factory agent connects to its own vMCP, which exposes only the tools its job needs.](https://berreta.franleplant.com/024/vmcp-inside-the-software-factory/#figure-figure-2)

## Original sources

- [vMCP inside the software factory](https://x.com/ZoharEiny/article/2126297831103213585) · 2026-11-27
