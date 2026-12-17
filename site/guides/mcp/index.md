# Model Context Protocol (MCP)

How MCP connects AI agents to tools, what a gateway does and why loading every tool definition can slow an agent down.

[Reading guide](https://berreta.franleplant.com/guides/mcp/)

## [What does an MCP server do?](https://berreta.franleplant.com/guides/mcp/#servers)

An MCP server gives a client a standard way to discover and call tools. A client can ask which operations are available and what inputs each one expects. For longer jobs, a server can expose a task whose progress the client checks later. The design question for a product team is which operations an agent needs to finish a real task.

- [MCP servers can now ship skills, run tasks, and more with Claude](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/) · [Markdown](https://berreta.franleplant.com/026/mcp-servers-can-now-ship-skills-run-tasks-and-mo/index.md)
- [Building Best-in-class Agent-Native Products (MCP/CLI/API)](https://berreta.franleplant.com/026/building-best-in-class-agent-native-products-mcp/) · [Markdown](https://berreta.franleplant.com/026/building-best-in-class-agent-native-products-mcp/index.md)

## [Why put a gateway in front of MCP servers?](https://berreta.franleplant.com/guides/mcp/#gateways)

A gateway gives teams one place to find and manage tools from many services. Uber built one after independent integrations multiplied across teams. Snap describes another concern. A tool request made on someone’s behalf has two identities, the person and the agent. The gateway checks whether both can perform the requested operation.

- [Designing MCP Gateway: Uber's MCP Management Platform](https://berreta.franleplant.com/013/uber-engineering-en-x-designing-mcp-gateway-uber/) · [Markdown](https://berreta.franleplant.com/013/uber-engineering-en-x-designing-mcp-gateway-uber/index.md)
- [MCP Gateway: How Snap Checks Both the Person and the Agent](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/) · [Markdown](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/index.md)

## [How can an agent use many tools with a small context window?](https://berreta.franleplant.com/guides/mcp/#context)

Loading hundreds of tool definitions can consume much of the space available for the task. One approach lets the agent look up the operations it needs and write a short program that calls them. The program can filter intermediate results before returning a small answer to the model. Cloudflare’s Code Mode is one implementation.

- [Code execution with MCP for efficient agents](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/) · [Markdown](https://berreta.franleplant.com/026/code-execution-with-mcp-for-efficient-agents/index.md)
- [Code Mode: give agents an entire API in 1,000 tokens](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/) · [Markdown](https://berreta.franleplant.com/026/code-mode-give-agents-an-entire-api-in-1-000-tok/index.md)
