# Building Best-in-class Agent-Native Products (MCP/CLI/API)

Berreta Futura · 2026-11-30 · ARTICLE · Eito Miyamura

[Article](https://berreta.franleplant.com/026/building-best-in-class-agent-native-products-mcp/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Why agents](https://berreta.franleplant.com/026/building-best-in-class-agent-native-products-mcp/#section-why-agents)
- [Do](https://berreta.franleplant.com/026/building-best-in-class-agent-native-products-mcp/#section-do)
- [Don’t](https://berreta.franleplant.com/026/building-best-in-class-agent-native-products-mcp/#section-don-t)
- [Newer spec and practice](https://berreta.franleplant.com/026/building-best-in-class-agent-native-products-mcp/#section-newer-spec-and-practice)

Agents are the new buyers in the economy. Making apps agent-native is existential: users have begun to drop apps that lack agent support. Most people don't want your custom agent; expose raw tools over MCP instead, then use an agent UX optimiser such as the ora.ai MCP to improve the loop. I've open-sourced these learnings in [MCP-Template](https://github.com/Miyamura80/MCP-Template).

## Why agents

- **Monetisation:** Figma's Q3 earnings highlighted that MCP customers grew full seats ~70% faster in Q1 than non-users.
- **Cutting-edge users:** they won't use products without MCP. Atlassian reported that customers using its MCP grew ARR roughly 2x as fast as non-adopters.
- **Growth:** ChatGPT alone commands 1.2 billion WAU who can discover your app through it.

## Do

- Make MCP the first-class product surface: good error messages, decoupled APIs, clear docs.
- Support deep links everywhere in your web dashboard.
- Ship a search_docs tool or skill. The most important things in the docs are your API spec and CIMD OAuth for agents. For features best not exposed to agents, such as billing, link into the dashboard.
- Make the MCP URL configurable: human-in-the-loop approval (e.g. `?hitl_approval=false`, with dangerous actions sending deep links to the dashboard), and whether dangerous tools exist at all (`?dangerous_tools=true`), so the agent doesn't get stuck.
- Optimise the CTA screen for time-to-connected-to-agent.
- Add a /feedback endpoint so stuck agents can report straight into Slack or Linear.
- Let agents loop on the ora.ai MCP (free for now, hence my recommendation) until the score stops improving, but understand the changes; some MCP standards are nuanced.

## Don't

- Don't make your agent the main UI unless it has ultra-specific functionality. If it's valuable, expose a talk_to_agent tool.
- Don't gate on MCP clients. It has no security upside, only annoyance, and guarantees no adoption by enterprises that reach tools through MCP gateways.
- Don't implement codemode, virtual bash or progressive discovery in your MCP layer. CC, Codex and OpenCode already do this at the harness layer, and tools not exposed as a flat hierarchy ruin composability.

## Newer spec and practice

- **MCP Apps:** super underrated, very good support in ChatGPT and Claude, a bit janky elsewhere. See gmailmcp.com (open source, MIT). They suit credential management: a UI for entering data that never flows into the LLM context window.
- **Server-initiated events:** not universal, but ChatGPT supports them. Events, not prompts, trigger the agent, which can keep babysitting a process. Webhooks for events that matter are mostly useful for power users.
- **Skills via MCP:** packaging skills in the server saves users installing them.
- **One CLI/MCP/API experience:** use MCP as the auth middleware for all three.
- **People:** @SamMorrowDrums (GitHub), @dsp_ (Anthropic) and @mxstbr (OpenAI), the MCP leads, plus @mattzcarey, @RhysSullivan and Sam's blog.

These learnings come from building sealgate.ai, which provides authentication, RBAC, DLP and PII infrastructure for enterprise-ready agents.

## Original sources

- [Building Best-in-class Agent-Native Products (MCP/CLI/API)](https://x.com/Eito_Miyamura/article/2127266431880568859) · 2026-11-30
