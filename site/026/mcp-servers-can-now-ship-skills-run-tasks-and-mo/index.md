# MCP servers can now ship skills, run tasks, and more with Claude

Berreta Futura · 2026-11-30 · ARTICLE · Anthropic

[Article](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Skills over MCP](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/#section-skills-over-mcp)
- [Long-running, interactive work](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/#section-long-running-interactive-work)
- [Foundations](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/#section-foundations)

MCP servers can now ship skills alongside their tools: Skills over MCP is in public beta in Claude. Servers also get ways to handle longer, more interactive work. Tasks and Elicitation are now generally available, and File Uploads is rolling out soon. Claude can now work with a server more like it works with another agent: learning from it, delegating to it, and exchanging input and files along the way.

## Skills over MCP

Tool names and descriptions tell Claude what a server can do, but don't cover how to handle specific use cases. Servers can now publish skills: best practices, step-by-step workflows, or playbooks tailored to a user's account or organization. Claude loads a skill only when it's needed, keeping context use low. Skills update with the server, so users have nothing separate to install.

Shopify uses them to help Claude design and update a merchant's online store end to end. Carta will help Claude draft and issue equity from an uploaded document (coming soon).

Public beta in Claude and Claude Code: on by default for Pro, Max, and Ultra plans; available to Team plans once an admin enables it; coming soon to Enterprise.

## Long-running, interactive work

**Tasks.** Tool calls used to have to finish before Claude could move on. Now servers can run operations that take time, or even full agent loops, while Claude keeps working and picks up the result when it's ready. ZoomInfo uses this for deeper account and contact research that previously took several prompts.

**Elicitation.** Some actions need a user's sign-off, like spending money or deleting data. A server can pause, ask through a form or link, then continue where it left off. Supabase confirms costs before creating a paid project and before running destructive SQL. GitHub has users enter a repository's name before an agent deletes it.

Tasks and Elicitation are generally available in Claude and Claude Code for Pro, Max, and Ultra plans, and rolling out to Team and Enterprise organizations.

**File Uploads.** Claude will be able to send PDFs, spreadsheets, and images to a server without passing them through the context window. Rolling out soon to Pro, Max, Ultra, and eligible Team and Enterprise plans.

All of these are part of the open MCP spec and its extensions, so a server that supports them works in any compatible client, not just Claude.

## Foundations

MCP now sees over 700 million monthly SDK downloads, and there are over 10,000 MCP connectors for Claude. Over the past year, MCP in Claude has become:

- **More token efficient:** tool search loads definitions only when needed, which can cut their context use by over 85% in multi-server setups.
- **Easier to scale:** the latest spec is stateless and supported across Claude products.
- **Simpler to authorize:** Enterprise Managed Auth lets admins authorize supported servers once.
- **More interactive:** MCP Apps brings full interfaces into Claude.

MCP is an open standard, hosted by the Agentic AI Foundation and shaped by the people who build on it.

Figure · [Skills over MCP (beta): an MCP server ships three layers to Claude.](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/#figure-figure-1)

Figure · [Tasks: Claude hands off a long-running job to an MCP server, keeps working, and picks up the result when it's ready.](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/#figure-figure-2)

## Original sources

- [MCP servers can now ship skills, run tasks, and more with Claude](https://claude.com/resources/articles/skills-over-mcp-tasks-and-more) · 2026-11-24
