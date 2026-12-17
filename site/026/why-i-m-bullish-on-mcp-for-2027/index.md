# Why I’m Bullish on MCP for 2027

Berreta Futura · 2026-11-30 · ARTICLE · Philipp Schmid

[Article](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Code Mode, structured outputs, and multimodality](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#section-code-mode-structured-outputs-and-multimodality)
- [Skills move inside MCP](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#section-skills-move-inside-mcp)
- [Always-on agents with MCP Events](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#section-always-on-agents-with-mcp-events)
- [MCP Apps](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#section-mcp-apps)
- [What still needs work](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#section-what-still-needs-work)
- [Beyond remote tool calls](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#section-beyond-remote-tool-calls)

MCP went through the full hype cycle in the last 18 months. Context bloat drove the backlash, and when Skills arrived most developers moved to CLIs and progressive disclosure. I never believed in that, and the sentiment is now changing. At Linear and Notion, agents create roughly half of all issues (~2.4M/week) and pages; Notion reports 60x MCP traffic growth. At Atlassian, MCP handles over 5M tool calls per workday, and 44% of those users sit outside software teams, where CLIs were never an option. The 2026-07-28 spec dropped stateful sessions and added official extensions. I'm bullish on MCP going into 2027.

## Code Mode, structured outputs, and multimodality

Real tasks almost always take more than one tool call. With plain tool calling, each step costs a model turn and dumps its payload into context, so the model's context becomes memory for intermediate results.

Code Mode gives the model a sandbox and exposes MCP tools as callable functions. It's already becoming the default in OpenCode 2.0, Claude Code, OpenAI Codex, Pi, and Factory Droid. It works best when a server declares **outputSchema** alongside **inputSchema**: the client generates typed stubs, the model chains calls in one script, filters and joins in memory, and returns only what matters.

Compared to CLIs, MCP servers are natively multimodal: a tool call can return **structuredContent** alongside image, audio, or resource blocks. Auth is cleaner too. CLIs force you to keep API keys on disk or in environment variables with broad permissions; an MCP client handles per-user OAuth 2.1 and scoped permissions outside the sandbox, so the agent never holds raw credentials.

## Skills move inside MCP

The Skills-plus-CLI versus MCP debate might come to an end. The Skills extension (**io.modelcontextprotocol/skills**) gives each skill a **skill://** URI, parsed frontmatter, and a file manifest with SHA-256 digests. When a vendor updates a skill, the digest changes and clients pull the new version, which solves one of the biggest headaches with Agent Skills: keeping a team in sync.

It stays light on context. On connect, the harness calls **skills/list** and injects only each skill's name and description. When the agent needs one, it loads the full **SKILL.md**, or caches the files locally by digest.

Anthropic just shipped Skills over MCP in public beta across Claude and Claude Code, letting servers like Shopify, HubSpot, and Atlassian serve playbooks tailored to each user's account or organization.

## Always-on agents with MCP Events

Until recently, MCP integrations were strictly pull-based; they couldn't wake an agent when something happened elsewhere. The MCP Events extension, now in beta, changes that with three delivery modes:

- **Webhook:** the server POSTs signed requests to a host callback while the user is away.
- **Push:** the server streams live updates over an open connection.
- **Poll:** the client checks on a timer, for local tools without a public URL.

When an event fires, the client tracks the cursor, deduplicates by **eventId**, and the harness wakes the agent, either in the same thread or in a new isolated one. A P0 alert at 2 a.m. can have a triage summary posted before anyone checks their inbox. Shop MCP and Vercel already ship event support. Combined with MCP Tasks, agents can handle async workflows without custom webhook glue.

## MCP Apps

Raw JSON and text aren't enough for a latency chart or a live dashboard. MCP Apps (**io.modelcontextprotocol/ui**) let servers return sandboxed interactive HTML inside compatible clients. Slack's new MCP client, Claude's interactive connectors, and Google Antigravity already support it.

## What still needs work

- **Observability and intent:** servers see tool calls, not the conversation, so most still don't know why they were called.
- **Discovery:** submitting to five registries doesn't scale; patterns like **/.well-known** with automated security scanning are needed.
- **Security:** untrusted webhook payloads, Code Mode sandboxes, and embedded iframes all widen the prompt-injection surface.

## Beyond remote tool calls

Clients are growing into full runtimes that combine Code Mode, typed outputs, Skills, Tasks, Events, and UI in one protocol. I think the best harnesses in 2027 will win on their MCP integration, and the harness itself should be an MCP server too: subagents run as Tasks, a shared board exposes tools to post findings and claim work, and Events wake the coordinator when a task finishes.

Good MCP servers expose tools for agents, not agents as tools. A single **ask_agent** endpoint starves a product of the context your agent already holds. Keep regular servers focused on typed tools and structured data, and reserve agent-as-server for long-running coordination across subagents, teams, or companies.

Figure · [MCP 2025 vs MCP 2027](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#figure-figure-1)

Figure · [Skills bundled inside MCP](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#figure-figure-2)

Figure · [MCP Events subscribe and webhook wake-up flow](https://berreta.franleplant.com/026/why-i-m-bullish-on-mcp-for-2027/#figure-figure-3)

## Original sources

- [Why I'm Bullish on MCP for 2027](https://x.com/_philschmid/article/2125945282072297794) · 2026-11-26
