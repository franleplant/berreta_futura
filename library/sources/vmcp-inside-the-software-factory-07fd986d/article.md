# vMCP inside the software factory

By Zohar Einy

We just announced at PortCon a new feature that solves one of the biggest pains with the MCP exposed by the software factory.

It’s called virtual MCP (vMCP).

Taking a step back, Port is a software factory platform, so the connectivity with the tech-tools  ecosystem is core to us. Once we connect to all the tech stack, we build a context layer on top and expose it via MCP to agents working inside the factory.

We came to realize agents can not swallow all the context and tools offered by Port at once, we need a way to segment it somehow.

Why? If the agent connects directly to Port’s MCP, it quickly blows up the agent input tokens with a bunch of tools. Only the descriptions themselves burn a massive amount of tokens...put aside the security issues you have when you give it so much redundant authority.

![](media/001.jpg)

The idea of vMCP is to create a virtual endpoint, exposing only a subset of chosen tools, skills and data from the factory. You can set the limit of tools usage, and rename the tools to your semantics.

As software engineers are now becoming factory engineers, the vMCP serves as a reusable element for all eng building factory lines. We advise to set up a vMCP per JTBD: cve-patching vMCP, on-call vMCP, prd vMCP, incident and triage vMCP, architect vMCP.

I like to think about it as JTBD-mcp.

![](media/002.jpg)

## Ok, so what’s inside the vMCP?

1. Once you create a vMCP, it gets its own URL with OAuth login.
2. You can choose which Port tools the vMCP exposes (like in a supermarket).
3. You can craft your own tools - it’s called virtual tools. The idea is to be able to:

- rename tools and rewrite its description, so the agent picks the right tool (eg. "create issue" exists in both Jira and Linear).
- show only the arguments the agent needs / tool.
- lock an argument to a fixed value, eg. the Slack channel to post to.
- limit an argument to allowed values, eg. deploy to test or staging only. If the agent sends production, Port returns an error.
- Each vMCP comes with its own instructions that the agent gets the moment it connects.

## What’s the difference between vMVP and regular gateways?

A gateway solves a different problem: how agents talk with the outside world.

We are not an AI gateway. We are a software factory platform. By nature, we expose a lot of tools to agents (connect to many third parties, hold a lot of engineering know-how, playbooks and runbooks, SDLC metadata, ownership, etc). So we built a first-class feature to pick which tools serve which JTBD inside the factory. If you want, think of it as a domain-specific gateway that is native for Port's software factory.

Could you build this yourself on top of Port with a gateway like LiteLLM? Yes, it's possible. But then you're running the gateway, handling authentication, and digging deep into configs and regexes. And it's not native to Port. You can't pick the parameters per blueprint, or shape the tools around your Port data, the way you can inside Port’s factory.

There's also the question of who owns it. In most orgs, the gateway belongs to an admin, usually security, not the factory builders. We want every team to build its own vMCP for its own agents. Today, every factory line you create in Port gets a vMCP it can work against, and any engineer can set one up and reused by others.

## Conclusion

vMCP is a critical capability for software factories.

Whether you build in house / use a commercial platform, I recommend you follow this pattern anyway. Otherwise every agent ends up with hundreds of tools, burns a lot of tokens, picks the wrong tool more often, and has way too much authority.

If you want to implement it in Port, here is a guide: [https://docs.port.io/agent-management/virtual-mcp-servers/](https://docs.port.io/agent-management/virtual-mcp-servers/)
