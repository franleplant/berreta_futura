# MCP Gateway: How Snap Checks Both the Person and the Agent

Berreta Futura · 2026-12-06 · ARTICLE · Snap Engineering

[Article](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [The call that failed](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-the-call-that-failed)
- [From local proxy to gateway](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-from-local-proxy-to-gateway)
- [Who is asking, and through which agent](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-who-is-asking-and-through-which-agent)
- [Credentials stay out of the gateway](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-credentials-stay-out-of-the-gateway)
- [Write access, one tool at a time](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-write-access-one-tool-at-a-time)
- [Owners build their own servers](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-owners-build-their-own-servers)
- [Still to do](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-still-to-do)
- [What we learned](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#section-what-we-learned)

When an agent acts for a person, a call to a restricted tool has to pass as both the person and the agent. Snap's MCP Gateway enforces that rule. It fronts more than 60 MCPs and over 1,100 tools. In the week ending October 11, 2026, people and Casper made about 1.6 million tool calls through it, and service accounts make several million more a week. An Agent Attestation Token carries both identities, Security's Auth Translation Service holds third-party credentials, service owners grant write access one tool at a time, and owners build their own MCP servers.

### The call that failed

One of the first MCP servers we tested worked locally. Behind a central gateway, the call failed as forbidden: the receiving service saw the MCP's service account, not the engineer. In another test, a PR an agent opened for an engineer looked as though the agent's GitHub app had opened it. Identity didn't make it all the way through the call chain.

Most internal systems assume a human at a browser. Agents break that assumption.

### From local proxy to gateway

The first version was built for people, on purpose. Approved MCPs ran through a local MCP Proxy, often as local Docker containers, and OAuth logins for Jira and Slack expired about daily. Past 10 MCPs, nobody wanted to manage that many containers.

We wanted a hosted model with one central API, continual updates, and better visibility and control. Docker MCP Enterprise Gateway felt closest to what we had in mind. We became design partners; Docker built the gateway core, and we integrated it into Snap's service mesh.

### Who is asking, and through which agent

Service-to-service auth loses the person who started the call. If A calls B and B calls C, C knows only B. Add an agent, and one agent identity stood in for everyone using it.

Each agent now has its own service account, starting with read-only default permissions. Agents act as themselves unless allowed to act for a person, as with Casper and a small set of allowlisted agents.

Developer Productivity and Snap Security built the Agent Attestation Token (AAT). It names the original requester, person or agent, and the agent making the call. Only a few trusted services can mint a token naming someone else, and each verifies the requester first; for a Slack request, we check Slack's signature and look up the sender. For restricted tools, the gateway checks both identities. An agent can't reach a team-restricted MCP if its person isn't on that team, and it can't use everything the person can, only what it was granted. Calls, authorizations and denials are recorded centrally.

### Credentials stay out of the gateway

Security proposed building per-user OAuth into an existing token service, the Auth Translation Service (ATS). Third-party credentials for servers behind the gateway live there, not in the gateway or the MCP servers. Users authenticate once, and ATS refreshes credentials where the provider allows it.

### Write access, one tool at a time

The GitHub MCP began read-only. Jira was our first write-capable MCP; GitHub PR writes and Slack posting followed.

Reads need care too. Prompt injection isn't fully solved, and text read from one tool can steer the next. So each tool is classified as read or write, destructive writes are flagged, and each MCP's data sensitivity is decided. A tool nobody has classified can't be granted.

For people, MCP access mostly mirrors what they can already do. For agents, grants come through PRs approved by the tools' listed approvers; destructive tools need approval from both the agent's team and the tool's owner. One on-call agent's PR added six read-only tools and nothing else. Since August 2026, over 60 agents have received tools beyond their defaults. The agent never gets the keys those services need.

### Owners build their own servers

Building MCP servers centrally didn't scale. A platform team now handles provisioning, service accounts, deploy pipelines and shared libraries; MCP owners handle their tool code and operations. The catalog grew from 2 servers in May 2026 to about 65 by October 11, 2026.

### Still to do

- Making the gateway the default, so a workflow behaves the same everywhere.
- Some riskier actions might need to pause for human confirmation, through MCP elicitation.
- Central enforcement could check combinations of grants, not just each tool.

### What we learned

- Build identity early.
- Plan for people outside engineering; they may become some of your biggest users.
- Carry the agent's identity as well as the person's.
- Keep user tokens out of the gateway and the MCP servers.
- Let owners build their own servers.
- Every tool costs context, so load tools on demand.

Figure · [Weekly tool calls through the MCP Gateway on a log scale, from late April to October 11, 2026. From August 8 the calls are split into people and Casper, and service accounts.](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#figure-figure-1)

Figure · [How a call carries both identities: the agent calls a tool with its Agent Attestation Token, the gateway reads the token and checks access, and the token travels on through the MCP server to the internal service.](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#figure-figure-2)

Figure · [AI clients reach the gateway through a local proxy and remote agents such as Casper connect directly. Third-party calls pass through the Auth Translation Service, which adds the user's credentials; internal calls carry the token to the internal service.](https://berreta.franleplant.com/028/mcp-gateway-how-snap-checks-both-the-person-and/#figure-figure-3)

## Original sources

- [MCP Gateway: How Snap Checks Both the Person and the Agent](https://eng.snap.com/mcp-gateway)
