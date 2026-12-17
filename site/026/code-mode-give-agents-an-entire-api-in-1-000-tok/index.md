# Code Mode: give agents an entire API in 1,000 tokens

Berreta Futura · 2026-11-30 · ARTICLE · Matt Carey

[Article](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Two tools](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#section-two-tools)
- [An example](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#section-an-example)
- [Why one server](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#section-why-one-server)
- [Other approaches](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#section-other-approaches)
- [Get started](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#section-get-started)
- [Looking forward](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#section-looking-forward)

Agents need many tools to do useful work, yet every tool added fills the model's context window. Code Mode answers this by letting the model write code against a typed SDK and executing that code safely in a Dynamic Worker Loader. Today we are introducing a new MCP server for the entire Cloudflare API that uses Code Mode. It exports two tools, `search()` and `execute()`, and consumes around 1,000 tokens. The footprint stays fixed no matter how many endpoints exist. An equivalent server without Code Mode would consume 1.17 million tokens, a 99.9% reduction (measured with tiktoken). We are also open-sourcing a Code Mode SDK in the Cloudflare Agents SDK.

### Two tools

`search()` hands the model the full Cloudflare OpenAPI spec, with all `$refs` pre-resolved, as an object it queries with JavaScript. The model narrows over 2,500 endpoints to the handful it needs. The spec never enters the model context; the agent does not read the map, it questions it.

```
async () => {
  const results = [];
  for (const [path, methods] of Object.entries(spec.paths)) {
    if (path.includes('/zones/') &&
        (path.includes('firewall/waf') || path.includes('rulesets'))) {
      for (const [method, op] of Object.entries(methods)) {
        results.push({ method: method.toUpperCase(), path, summary: op.summary });
      }
    }
  }
  return results;
}
```

`execute()` gives the model an authenticated `cloudflare.request()` client. Its code can make requests, handle pagination, check responses, and chain operations in a single execution.

Both run in a Dynamic Worker isolate: a lightweight V8 sandbox with no file system, no environment variables to leak through prompt injection, and external fetches disabled by default.

### An example

Told to "protect my origin from DDoS attacks," an agent learns from the docs to put WAF and DDoS rules in front of the origin. It then:

- searches the spec for zone WAF and ruleset endpoints;
- inspects the ruleset schema and finds the phases it needs, `ddos_l7` and `http_request_firewall_managed`;
- lists the zone's rulesets and sees that managed DDoS and WAF rulesets already exist;
- fetches both entrypoint rulesets in one execution.

From searching the spec to fetching the configurations, this took four tool calls.

### Why one server

We started with MCP servers for individual products, each exporting a fixed set of tools. This worked while the tool set was small, but no collection of hand-maintained servers could keep up with over 2,500 endpoints. When we add new products, the same `search()` and `execute()` paths discover and call them. The server also supports the GraphQL Analytics API. It is OAuth 2.1 compliant and downscopes the token to the permissions the user approves when connecting.

### Other approaches

- **Client-side Code Mode** requires the agent to ship with secure sandbox access.
- **Command-line interfaces** are self-documenting, but the agent needs a shell, which not every environment provides and which introduces a much broader attack surface than a sandboxed isolate.
- **Dynamic tool search** shrinks context use, but requires a search function that must be maintained and evaluated, and each matched tool still uses tokens.

Each approach solves a real problem. For MCP servers specifically, server-side Code Mode combines their strengths: fixed token cost regardless of API size, no changes on the agent side, progressive discovery built in, and safe execution in a sandboxed isolate.

### Get started

Point your MCP client at the server and you'll be redirected to Cloudflare to authorize and select permissions:

```
{
  "mcpServers": {
    "cloudflare-api": {
      "url": "https://mcp.cloudflare.com/mcp"
    }
  }
}
```

For CI/CD or automation, pass a user or account API token as a bearer token in the `Authorization` header.

### Looking forward

Agents rarely talk to one service, and each additional MCP server brings the same context pressure. Cloudflare MCP Server Portals compose multiple servers behind a single gateway. We are building a first-class Code Mode integration for them, with the same fixed-token footprint regardless of how many services sit behind the gateway.

Figure · [What it costs to put the Cloudflare API in front of an agent: Code Mode needs two tools and about 1,000 tokens.](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#figure-figure-1)

Figure · [Server-side Code Mode: the agent writes code against a typed API, and the MCP server runs it in a sandboxed isolate.](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/#figure-figure-2)

## Original sources

- [Code Mode: give agents an entire API in 1,000 tokens](https://blog.cloudflare.com/code-mode-mcp/) · 2026-02-20
