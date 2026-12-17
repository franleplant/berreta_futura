# Workload Authorization Grant: an open standard for secure agent access

Berreta Futura · 2026-12-14 · ARTICLE · Anthropic

[Article](https://berreta.franleplant.com/029/workload-authorization-grant-an-open-standard-fo/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [The trouble with shared keys](https://berreta.franleplant.com/029/workload-authorization-grant-an-open-standard-fo/#section-the-trouble-with-shared-keys)
- [How it works](https://berreta.franleplant.com/029/workload-authorization-grant-an-open-standard-fo/#section-how-it-works)
- [Who supports it](https://berreta.franleplant.com/029/workload-authorization-grant-an-open-standard-fo/#section-who-supports-it)
- [An open standard](https://berreta.franleplant.com/029/workload-authorization-grant-an-open-standard-fo/#section-an-open-standard)
- [Getting started](https://berreta.franleplant.com/029/workload-authorization-grant-an-open-standard-fo/#section-getting-started)

Today we're introducing support for Workload Authorization Grant (WAG), an open standard built on OAuth. Each agent gets its own short-lived credential and scoped access, so it can be traced across systems and revoked without affecting other deployments. WAG is co-authored by Anthropic and is in public beta in Claude Tag and private beta in Claude Managed Agents.

## The trouble with shared keys

A key shared by every agent identifies none of them. Authorization today often assumes a person is behind every request. That works when an agent acts for one person and can use their sign-in. It breaks down when agents work for teams and organizations and rely on a shared API key or service account. Then:

- Systems can't tell which agent is calling.
- Agents often get more access than they need.
- Cutting off one agent means replacing the key for all of them.

## How it works

The agent's platform, such as Claude Tag or Claude Managed Agents, issues it a short-lived credential. The agent presents it to a system's authorization server, which checks that it came from a trusted platform and returns an access token. There are no shared keys, and access is scoped to the agent's permissions.

## Who supports it

- **Agent platforms** issue WAGs. Claude Managed Agents issues them from a credential vault, so long-running agents can reach MCP servers without stored API keys. In Claude Tag, admins use [federated agent access](https://claude.com/docs/claude-tag/admins/federated-access/overview) to choose which Slack channels can reach a system.
- **MCP servers** accept WAGs, with every request tied to a specific agent. Datadog and PostHog support WAG. Datadog's agents, built on Claude Managed Agents, use it to sign in to its MCP server.
- **Identity providers** sit between agents and MCP servers, so a server only needs to trust a company's identity provider. Defakto supports WAG today, and Okta is building support.

CVS Health uses WAG to connect agents built on Claude Managed Agents to its internal MCP servers. Teams across the organization can build agents without an administrator setting each one up by hand.

## An open standard

WAG is proposed as an [IETF draft](https://datatracker.ietf.org/doc/html/draft-carleton-workload-authz-grant), co-authored by engineers from Anthropic, Defakto, Okta, OpenAI, and Ping Identity. We encourage developers of agent platforms and MCP servers to learn more about supporting WAG.

## Getting started

- **Claude Tag** (public beta): [docs](https://claude.com/docs/claude-tag/admins/federated-access/authorization-server).
- **Claude Managed Agents** (private beta, [hosted](https://platform.claude.com/docs/en/managed-agents/overview) and [self-hosted](https://platform.claude.com/docs/en/managed-agents/self-hosted)): [request access](https://claude.com/form/workload-authorization-grants).
- **MCP servers**: [accept WAGs](https://platform.claude.com/docs/en/managed-agents/accept-workload-authorization-grants) from Claude Managed Agents, or support any platform with the [protocol extension](https://github.com/modelcontextprotocol/ext-auth/blob/main/specification/experimental/workload-identity-federation.mdx).
- **Agent platforms and other tools**: read the [specification](https://datatracker.ietf.org/doc/draft-carleton-workload-authz-grant/) and follow it on [GitHub](https://github.com/pcarleton/draft-carleton-workload-authz-grant).

Figure · [The agent platform signs and issues each agent its own WAG; the agent presents it to an auth server (its own or an IdP) for an access token, then calls the MCP server or API with that token.](https://berreta.franleplant.com/029/workload-authorization-grant-an-open-standard-fo/#figure-figure-1)

## Original sources

- [Workload Authorization Grant: an open standard for secure agent access](https://claude.com/resources/articles/workload-authorization-grant) · 2026-12-08
