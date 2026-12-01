# Building Best-in-class Agent-Native Products (MCP/CLI/API)

By Eito Miyamura · 🌉 SF Nov 20- Dec 2nd

## Summary

TLDR:

- Making apps agent-native as 1st-class citizens is existential moving forward as users have begun to drop apps that lack agent support
- Most people don’t want to use your “custom agent” on your software app; please expose MCP to raw tools instead.
- Use Agent Experience optimiser like ora.ai MCP to optimise loop Agent UX / Experience

I’ve open-sourced all these learnings in [https://github.com/Miyamura80/MCP-Template](https://github.com/Miyamura80/MCP-Template) for all to use, which incorporates many of these agent-native product building best practices.

## Why focus on agents / Agent UX?

You should focus on agent UX/MCPs, because:

- **Higher monetisation:** For e.g. [Figma Q3 Earnings](https://s206.q4cdn.com/973901332/files/content_files/Figma-Q3-2026-Prepared-Remarks.pdf#page=7) highlighted MCP customers grew full seats ~70% faster in Q1 than non-users.
- **Cutting-edge users will not use products without MCP:** Agents are increasingly bigger users of your application, able to ping your app 24/7, for e.g. [**Atlassian** reported](https://s206.q4cdn.com/270053503/files/content_files/TEAM-Q1-2027-Shareholder-Letter.pdf#page=6) that customers using its MCP grew ARR **roughly 2x as fast** as non-adopters.
- **Growth:** Big agents (ChatGPT, Claude, Muse) provide immense growth opportunities, for e.g. ChatGPT alone commands 1.2 billion WAU who can discover your app through them.

![](media/001.png)

## Dos with MCP Design

- Make MCPs the 1st-class citizen product surface - ensure any feature is built with agent ergonomics/behaviour in mind (e.g. investing in good error messages, or decoupled APIs, not confusing docs, etc)
- Ensure your web dashboard supports good deep-links everywhere (e.g. `/dashboard/settings/api-keys/create?name=new-api-key?expiration=none`)
- Search_docs tool / skill: Let agents understand how to use your MCP by searching your docs. Ensure to ship your:
- API spec + CIMD Oauth for agents in docs which is the most important thing.
- Deeplinks to your product web dashboard for ALL other features best not exposed to agents (e.g. billing etc)
- Make your MCP URL configurable, based on user preference - e.g.
- Let dangerous run without human-in-the-loop (HITL) - by default should be on ?hitl_approval=false - for any dangerous actions, should send deeplinks to dashboard
- Include dangerous tools: https://mcp.sealgate.ai/mcp/?dangerous_tools=true - sometimes you want agents to only have access, sometimes not have the tool at all, so it doesn’t get stuck
- CTA Screen for adding MCP to user agents should optimise time-to-connected-to-agent for the user adding the MCP: see https://eito.me/ui/mcp-cta as a reusable component w source code you can steal!

![](media/002.png)

- Have a /feedback endpoint for MCP servers, so agents who get stuck in it can send feedback directly, fed into slack/ticketing systems like Linear.
- Use @oradotai MCP (free for now hence recommend) to optimise the “agent UX” of your website - let agents just keep looping until it can no longer optimise the score, make sure you understand some of it as some MCP standards are nuanced

![ora.ai MCP Web Interface](media/003.jpg)

## Don’ts with MCP Design

- No one wants to use your agent as the main UI, unless it has some ultra-specific functionality, please just expose the raw capability - If you really think the agent is valuable, just expose a talk_to_agent MCP tool
- Don’t gate on MCP clients: Let users OAuth from any MCP client they want; Some MCPs (cough*) only support select MCP clients that can authenticate, which essentially has no security upside, only unnecessary annoyance. Also it’s a guaranteed way to not get adoption by enterprise clients who use MCP gateways to use tools.
- Don’t implement codemode / virtual bash / progressive discovery in your MCP layer. Modern harnesses (CC / Codex / OpenCode) all support codemode on the harness-layer, and so not exposing MCP tools as a flat hierarchy ruins composability

## Assortment of new MCP spec, best practices, people

- MCP Apps - Super underrated, very good support in ChatGPT/Claude, but otherwise a bit janky, creates novel experiences (e.g. see [gmailmcp.com](http://gmailmcp.com/), Open Source, MIT, for managing email in-sync with Claude). Has unique applications IMO with credential management, where you can prompt UIs to bring up UI for inputting data, that doesn’t flow to the LLM Context window

![gmailmcp.com MCP and previews of rendering Gmail-like interactive interface in the Claude Chat UI.](media/004.jpg)

- MCP Server-initiated events: This isn’t universal, but for e.g. ChatGPT supports it. This essentially allows triggering agents via events rather than you prompting i
- Related: Supporting Webhooks for events that matter from your application - mostly useful for power users
- This means chat threads can constantly check in on special events you throw at it, and agents can keep babysitting the process as they go along
- MCPs support [packaging skills via MCP](https://modelcontextprotocol.io/extensions/skills/overview), which saves the effort of installation of skills to use your product!
- Unified 3-layer CLI/MCP/API experience - use MCP as the auth middleware, and enable use of CLI/MCP/API ([Github Template](https://github.com/Miyamura80/mcp-template))
- Follow @SamMorrowDrums (Github), @dsp_ (Anthropic) and @mxstbr (OpenAI) respectively as the MCP leads respectively and see what they announce, as well as @mattzcarey, @RhysSullivan! (As well as [Sam’s blog](https://sam-morrow.com/blog))

Hope this was helpful! These are all of the learnings we’ve accumulated over the course of building sealgate.ai - the easiest way to prompt what agents can/can’t do, and help developers build enterprise-ready agents to accelerate their time-to-market by providing all the difficult authentication, RBAC, DLP, PII infrastructure out of the box.

Big thanks to @rachelnabors for reviewing the draft and giving feedback!
