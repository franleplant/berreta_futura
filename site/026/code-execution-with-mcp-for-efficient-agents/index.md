# Code execution with MCP for efficient agents

Berreta Futura · 2026-11-30 · ARTICLE · Adam Jones and Conor Kelly

[Article](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Where the tokens go](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/#section-where-the-tokens-go)
- [Tools as code](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/#section-tools-as-code)
- [What code execution buys](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/#section-what-code-execution-buys)
- [The cost](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/#section-the-cost)
- [Summary](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/#section-summary)

MCP gives agents one protocol for reaching external systems, and developers now routinely connect agents to hundreds or thousands of tools. Loading every tool definition upfront, and passing every intermediate result through the model, slows agents and raises costs. A solution is to present MCP servers as code APIs: the agent writes code, loads only the tools it needs, and processes data in the execution environment before anything returns to the model. In one case this cut token usage from 150,000 to 2,000, a saving of 98.7%. Running agent-generated code requires a secure, sandboxed environment, and that cost should be weighed against the gains.

## Where the tokens go

Two common patterns can increase cost and latency.

**Tool definitions overload the context window.** Most MCP clients load all definitions upfront. Connected to thousands of tools, an agent will need to process hundreds of thousands of tokens before reading a request.

**Intermediate results pass through the model.** Ask an agent to move a meeting transcript from Google Drive to a Salesforce lead, and the full transcript flows through context twice: once when read, once when written out again. For a 2-hour sales meeting, that could mean an additional 50,000 tokens. Larger documents may exceed the context window, and models may be more likely to make mistakes when copying data between calls.

## Tools as code

One approach is to generate a file tree: a directory per server, a TypeScript file per tool. The transcript task becomes:

```typescript
const transcript = (await gdrive.getDocument({ documentId: 'abc123' })).content;
await salesforce.updateRecord({
  objectType: 'SalesMeeting',
  recordId: '00Q5f000001abcXYZ',
  data: { Notes: transcript }
});
```

The agent lists `./servers/` to find what exists, then reads only the tool files it needs. That is where 150,000 tokens become 2,000. Cloudflare published similar findings under the name "Code Mode." The core insight is the same: LLMs are adept at writing code, and developers should take advantage of this strength.

## What code execution buys

- **Progressive disclosure.** Models read definitions on demand. Alternatively, a `search_tools` tool, with a parameter for detail level, lets the agent find and load only what it needs.
- **Smaller results.** From a 10,000-row spreadsheet, the agent filters in code and sees five rows.
- **Control flow.** Loops, conditionals and error handling run as code. Polling Slack for "deployment complete" in a `while` loop is more efficient than alternating tool calls and sleep commands through the agent loop, and the environment, not the model, evaluates the if-statements, saving time to first token.
- **Privacy.** Intermediate results stay in the execution environment by default; the agent sees only what you log or return. The harness can also tokenize PII, so the model sees `[EMAIL_1]` while real emails flow from Google Sheets to Salesforce without ever passing through it. You can use this to define deterministic rules about where data may flow.
- **State and skills.** Agents can write intermediate results to files and resume later. They can save working code as reusable functions; adding a `SKILL.md` turns these into a Skill. Over time, the agent builds a toolbox of higher-level capabilities.

## The cost

Code execution introduces its own complexity. It requires sandboxing, resource limits and monitoring: operational overhead and security considerations that direct tool calls avoid. The benefits should be weighed against these costs.

## Summary

Once too many servers are connected, tool definitions and results can consume excessive tokens. Context management, tool composition and state persistence feel like new problems, but the solutions are old ones from software engineering. If you implement this approach, we encourage you to share your findings with the MCP community.

Figure · [Image of how the MCP client works with the MCP server and LLM.](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/#figure-figure-1)

## Original sources

- [Code execution with MCP for efficient agents](https://www.anthropic.com/research/code-execution-with-mcp) · 2025-11-04
