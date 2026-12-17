# Introducing Agent Tokenomics Framework: govern and optimize agentic AI costs on Amazon Bedrock AgentCore

Berreta Futura · 2026-12-14 · ARTICLE · Dhammika Sriyananda, Rajdeep Banerjee, Ray Strickland

[Article](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [The three pillars](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#section-the-three-pillars)
- [The four components](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#section-the-four-components)
- [Enforcement and metering](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#section-enforcement-and-metering)
- [The loop](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#section-the-loop)
- [Deploy](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#section-deploy)
- [Contributing](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#section-contributing)

Agents spend tokens on every reasoning step, tool call, and turn of growing context, and the cost compounds across thousands of sessions, often unseen until the bill arrives. Cutting cost once isn't the hard part; keeping it down is. Today we're launching the Agent Tokenomics Framework, an open source reference solution (Apache 2.0) on GitHub that runs on Amazon Bedrock AgentCore with the Strands Agents SDK. It answers three questions with three pillars: what to fix first (optimization), how to stay within limits (governance), and how to prove it worked (observability). We'd like the community's help extending it.

## The three pillars

Optimization pays off fast, because most of an agent's cost is the same tokens paid for over and over. Governance guards against the outlier run whose cost can spike within seconds, long before a billing alarm notices, because billing data can take hours to update. Observability shows where your tokens go, so you can confirm that a change really saved money.

## The four components

Each builds on the one before.

**Sample application plane.** A supervisor-based customer-support app for an e-commerce platform. A Claude Sonnet 5.5 orchestrator routes questions to Claude Haiku 5.5 specialists: an Order agent and a Knowledge agent. It's deliberately complex for demonstration. We launch with these patterns, each toggled from the control plane and benchmarked, and more are coming:

- **Prompt-cache placement:** reuse the stable prefix instead of reprocessing it.
- **Context management:** mask older tool history; use Strands' sliding-window and summarizing managers.
- **Model routing:** an LLM-as-a-judge sends simpler prompts to a cheaper model.
- **System-prompt optimization:** remove repeated instructions; ship a frozen, versioned prompt.
- **Conversation memory:** AgentCore Memory, a baseline that supports the other patterns.

**Control plane.** Where an operator sees cost, sets limits, and proves savings without touching the agent's code:

- **Analytics:** dollarized spend and savings by agent, user, and time window.
- **Governance:** per-user daily and monthly quotas, a per-minute throttle, per-agent ceilings, a per-session budget. When a limit trips, the agent stops cleanly and says which limit applied.
- **Feature flags:** patterns switch on or off with no redeploy, picked up on the next turn, and can be applied by user tier or type.
- **Benchmarking:** the same multi-turn conversations run twice, baseline and candidate, comparing tokens in and out, cost per session, model calls, and signed cost gain.

**Tokenomics Advisor.** A read-only assistant you ask in plain language ("why did cost jump this week?"). It grounds answers in the Metrics table, feature flags, governance settings, and a Bedrock Knowledge Base on S3 Vectors holding the pattern catalog.

**Agent Skill.** Packaged in the Agent Skills open format, usable in Kiro and other compatible tools. It reads your codebase and points out where caching, routing, or a budget belongs, so the patterns land before the agent ships.

## Enforcement and metering

A `BeforeModelCallEvent` hook checks each user's quota before every model call, on the orchestrator and both specialists. Strands' limits cap iterations and tokens per agent call; Bedrock's `maxTokens` caps output. The agent still calls Bedrock directly, so prompt caching stays intact.

After every turn, the agent publishes a usage event to EventBridge: input, output, and cache tokens, model IDs, dollar cost, tags for user, session, and agent, and any limit hit. A Lambda consumer writes it to a DynamoDB Metrics table, the single source of truth for analytics, reports, and the Advisor.

## The loop

Fix it with patterns and benchmarks. See it in analytics and through the Advisor. Control it with guardrails. Then repeat. You can enter at any step.

## Deploy

Everything runs in your own AWS account; nothing is centrally hosted. You'll need AWS CLI v2, Bedrock access to Claude Sonnet 5.5, Claude Haiku 5.5, and Amazon Nova Lite, Python 3.12+, Node.js 20.19+ or 22.12+, and Docker, Finch, or Podman for the ARM64 images. Supported Regions: US East (N. Virginia), US East (Ohio), US West (Oregon).

```bash
git clone https://github.com/awslabs/agent-tokenomics-framework
cd agent-tokenomics-framework
bash scripts/deploy-all.sh
```

Remove everything with `bash scripts/destroy-all.sh`.

## Contributing

The implementation is tied to AgentCore and Strands, but the patterns still apply elsewhere, and porting them is a contribution we're interested in. We especially welcome new techniques and control plane features, other agent SDKs, Bedrock model-specific patterns, and Agent Skill support for more coding tools.

One partner, SourceFuse, reports avoiding 30,000–45,000 tokens per run and reducing revision token usage by 70–80% in specific workflows through deterministic workflows and targeted agent execution.

Figure · [The application plane sends usage events through EventBridge to the Tokenomics Control Plane, which sets the plans and flags the agents enforce.](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#figure-figure-2)

Figure · [The chat UI calls a supervisor agent on AgentCore Runtime, which delegates to order and knowledge agents using Amazon Bedrock and AgentCore Memory.](https://berreta.franleplant.com/029/introducing-agent-tokenomics-framework-govern-an/#figure-figure-3)

## Original sources

- [Introducing Agent Tokenomics Framework: govern and optimize agentic AI costs on Amazon Bedrock AgentCore](https://aws.amazon.com/blogs/opensource/introducing-agent-tokenomics-framework-govern-and-optimize-agentic-ai-costs-on-amazon-bedrock-agentcore/) · 2026-12-07
