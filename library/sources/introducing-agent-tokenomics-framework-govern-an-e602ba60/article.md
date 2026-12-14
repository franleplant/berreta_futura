# Introducing Agent Tokenomics Framework: govern and optimize agentic AI costs on Amazon Bedrock AgentCore

By Dhammika Sriyananda, Rajdeep Banerjee, and Ray Strickland · AWS Open Source Blog · 07 DEC 2026

As organizations move agentic AI workloads from pilot to production, token cost becomes hard to control and even harder to explain.

AI agents work through multi-step reasoning loops, repeated tool calls, and a growing context. Each step spends tokens, the cost compounds across every session, and small inefficiencies in your agents’ behavior repeat across thousands of sessions. They accumulate as undifferentiated token spend, often staying invisible until your bill arrives.

Cutting cost once isn’t the hard part; keeping it down is. Agents behave differently every run, and a change that cuts cost today can regress after the next deploy. Token cost needs the same discipline as any other production concern: optimize it with evidence, cap it before it spikes, and measure it continuously.

That’s why today we’re launching the [**Agent Tokenomics Framework**](https://github.com/awslabs/agent-tokenomics-framework) and sharing it as an open source reference solution (Apache 2.0 licensed) on GitHub: an implementation of the code, configurations, and design patterns for optimizing, controlling, and explaining agent token cost. The reference solution runs on Amazon Bedrock AgentCore with the Strands Agents SDK, and we’d like the community’s help extending it.

**What tokenomics means for AI agents**

When you run agents in production, you end up asking the same three questions about token cost, every time: *What do I fix first to reduce cost? How do I keep it within limits? How do I prove it worked?* Tokenomics answers them with three pillars: **token optimization**, **governance**, and **observability**. Figure 1 maps each question to its pillar.

![Diagram showing the statement "My agent costs too much and sometimes spikes" branching into three questions. "What do I fix first?" leads to Optimization: spend fewer tokens on the typical run. "How do I keep it within limits?" leads to Governance: cap the outlier run before it blows the budget. "How do I prove it worked?" leads to Observability: see cost in dollars, prove the win.](media/001.png)

*Figure 1: The three pillars of agent tokenomics*

Each pillar tackles a different side of the problem. Optimization pays off fast, because most of an agent’s cost is the same tokens paid for over and over. Governance guards against the outlier run whose cost can spike within seconds, long before a billing alarm notices, because billing data can take hours to update. Observability shows you where your tokens actually go, so you can spot cost patterns, find improvements, and confirm that a change really saved money.

The framework implements tokenomics design patterns across these three pillars, using primitives that Amazon Bedrock AgentCore and agent SDKs already provide (prompt caching, hooks, execution limits, memory), and adds custom capabilities that give you more options to improve tokenomics in your solutions.

**Inside the Agent Tokenomics Framework**

In the Agent Tokenomics Framework, you get a sample agentic application with optimization patterns, a control plane to operate and govern them, an Advisor agent to help you decide what to do next, and a developer tool to build them into your code from the start. Figure 2 shows how they fit together, with a clean separation between a lean application plane that answers users and applies the patterns, and a control plane that owns token cost operations.

![The application plane sends usage events through EventBridge to the Tokenomics Control Plane, which sets the plans and flags the agents enforce.](media/002.png)

*Figure 2: Agent Tokenomics Framework solution architecture*

It all deploys with the AWS CDK, using [Amazon Bedrock AgentCore Runtime](https://aws.amazon.com/bedrock/agentcore/), [Amazon Bedrock](https://aws.amazon.com/bedrock/), and [Amazon DynamoDB](https://aws.amazon.com/dynamodb/). It also depends on the open source [Strands Agents SDK](https://strandsagents.com/) for orchestration and the [Cloudscape Design System](https://cloudscape.design/) for both UIs.

The framework’s implementation of these best practices is tied to Amazon Bedrock AgentCore and Strands. If you run agents elsewhere, the same design patterns still apply, and porting and improving them is one of the [contributions](https://github.com/awslabs/agent-tokenomics-framework/blob/main/CONTRIBUTING.md) we’re interested in.

The Agent Tokenomics Framework has four main components, and each one builds on the one before it:

**1. Sample agentic application (application plane)**

This is a sample **multi-agent application plane** that shows, end to end, how each tokenomics design pattern is actually implemented. The use case is a supervisor-based, multi-agent **customer-support application for an e-commerce platform**, built on the Strands Agents SDK and hosted on Amazon Bedrock AgentCore Runtime. It has two specialist agents: an **Order agent** that answers questions about a customer’s orders (status, tracking, history), and a **Knowledge agent** that answers policy and how-to questions from the support knowledge base.

![The chat UI calls a supervisor agent on AgentCore Runtime, which delegates to order and knowledge agents using Amazon Bedrock and AgentCore Memory.](media/003.png)

*Figure 3: Reference application plane*

A Claude Sonnet 5.5 orchestrator routes each shopper’s question to Claude Haiku 5.5 specialist agents for orders and support knowledge. The agentic application is deliberately complex for demonstration purposes, covering repeated loops, delegation, and a large, stable system prompt for the patterns to work on. It illustrates how the tokenomics patterns can be implemented – swap in your own workload and the same patterns apply.

This is where the **token optimization** patterns live. You can toggle each pattern on from the control plane and benchmark it to measure the cost benefits. We launch with the patterns below, and more are coming:

- **Prompt-cache placement** — order the prompt and place cache breakpoints so the model reuses the stable prefix instead of reprocessing it every call.
- **Context management** — keep the context window from growing unbounded by masking older tool history and using Strands’ native sliding-window and summarizing conversation managers.
- **Model routing by step complexity** — use an LLM-as-a-judge to classify the complexity of each incoming prompt, then route simpler prompts to a cheaper model and harder ones to a more capable model, which lowers cost.
- **System-prompt optimization** — remove repeated instructions from the system prompt and ship the shorter text as a frozen, versioned prompt.
- **Conversation memory** — keep context across turns with Amazon Bedrock AgentCore Memory. It serves as a baseline feature that supports other patterns, such as prompt-cache placement and context management, and lets you measure how each one affects cost.

Beyond the optimization patterns, the application plane also enforces the token limits you define in governance at the control plane.

**2. Tokenomics Control Plane**

The control plane is a single pane of glass for admins to manage everything about the tokenomics implemented in the application plane. It provides a dedicated dashboard and control UI for an agent’s token economics, where an operator sees cost, sets limits, and proves savings without ever touching the agent’s code.

![The admin UI calls a control plane API, backed by DynamoDB tables for metrics, benchmarks, usage plans, and flags.](media/004.png)

*Figure 4: Tokenomics control plane*

It provides the tools and capabilities to operate the token **governance** and **observability** pillars, along with the tokenomics operations of the application plane. The core features are:

- **Token analytics (observability)** — shows dollarized token spend, savings, and usage broken down by the dimensions that matter to the business, such as by agent, by user, and by time window. This gives you deep visibility into how token usage and cost vary with the way end users use the application plane.
- **Token governance** — prevents overuse and misuse of tokens by agents. Admins author usage plans that the running agent enforces on every turn, such as per-user daily and monthly quotas, a per-minute throttle, per-agent ceilings, and a per-session budget. When a limit trips, the agent stops the run cleanly instead of crashing and shows a note explaining which limit applied.
- **Feature flags** — switches each optimization pattern on or off on the live agent in the application plane, with no code change or redeploy. The agent picks up the change on its next turn, so you can roll a pattern out or back and compare the results safely. This also lets you apply patterns selectively, for example by user tier or type, when the business needs it.
- **Benchmarking** — compares combinations of optimization patterns side by side and shows the financial benefit of each. A benchmark runs the same multi-turn conversations twice on identical inputs – once with a baseline feature set and once with a candidate set that includes the patterns you want to test. It then compares tokens in, tokens out, cost per session, model calls, and the signed cost gain between the two runs.

**Enforcing token limits**

The limits you set from the control plane are enforced inside the agent loop of the application plane through [Strands hooks](https://strandsagents.com/docs/user-guide/sdk/agents/hooks/), native Strands limits, and Bedrock model settings. A BeforeModelCallEvent hook checks each user’s quota before every model call, Strands’ limits cap iterations and tokens per agent call, and Bedrock’s maxTokens caps output. The same quota hook is attached to the orchestrator and both specialist agents, so no model call skips the check. The agent keeps calling Bedrock directly, so prompt caching stays intact.

**Metering tokenomics events**

The control plane is only as good as the data it receives. After every turn, the application plane emits a usage event with input, output, and cache tokens, the model IDs used, and the cost in dollars. Each event is tagged by user, session, and agent, and includes any governance limit that was hit. The agents publish these events to an [Amazon EventBridge](https://aws.amazon.com/eventbridge/) bus, giving you a centralized, event-driven pipeline from the application plane to the control plane.

![Agents publish usage events to Amazon EventBridge, and a Lambda metrics consumer writes them to the Metrics table.](media/005.png)

*Figure 5: Tokenomics metering with Amazon EventBridge*

On the control plane, an [AWS Lambda](https://aws.amazon.com/lambda/) metrics consumer aggregates and refines these events into an Amazon DynamoDB Metrics table, the single source of truth for every tokenomics metric. The observability widgets, governance reports, and Advisor recommendations all read from it.

**3. Tokenomics Advisor**

The Tokenomics Advisor makes the control plane agentic. It’s a **read-only conversational assistant** you ask in plain language — *“what should I fix next to optimize cost?”*, *“why did cost jump this week?”*, *“which agent costs the most?”* It reads your own usage data and answers with real metrics and numbers derived from the application plane rather than guesses from the model.

![The Tokenomics Advisor agent on AgentCore Runtime reads metrics, plans, and flags, and uses Amazon Bedrock and the Advisor knowledge base.](media/006.png)

*Figure 6: Tokenomics Advisor*

The Advisor is a Strands agent running on its own Amazon Bedrock AgentCore Runtime. When an admin asks a question in the control plane, the Advisor grounds its answer in four data sources: the centralized Metrics table, the current feature flags, the governance settings, and an [Amazon Bedrock Knowledge Base](https://aws.amazon.com/bedrock/knowledge-bases/) on [Amazon S3 Vectors](https://aws.amazon.com/s3/features/vectors/) that holds the catalog of tokenomics design patterns. It then combines them into an LLM-generated answer with a concrete next step.

**4. Tokenomics Agent Skill**

All three pieces so far help once an agent is *running*. Token cost is easiest to fix before the agent ships, so the last piece shifts left, to where the agent is written. The Tokenomics Agent Skill is a developer tool packaged in the [Agent Skills](https://agentskills.io/) open format which is adopted by a growing number of AI coding tools, so you can use it in [Kiro](https://kiro.dev/) as well as in other compatible tools.

As you build an agent, it reads your codebase and surfaces the right tokenomics moves in context — where to place prompt caching, which steps to route to a cheaper model, where a budget or output cap belongs — so the tokenomics design patterns land in the code the first time, instead of being retrofitted after the bill arrives.

**How it works: from cost signals to proven token savings**

Put the four pieces together and you get a loop you can run continuously, whether you are building a new agentic application or tuning one already in production. Each step uses a different part of the framework, and you can enter at any step:

- **Fix it:** Instrument your agentic application with the patterns, use the Agent Skill to build them into your code, and enable the features you need in the control plane. Then benchmark against a baseline to confirm that what you built brings a financial benefit.
- **See it:** Analytics gives you observability into the token economics of your live agents. Use it to validate the patterns you implemented and ask the Advisor to identify further areas to improve.
- **Control it:** Set token governance guardrails. This keeps token usage within your limits as traffic grows and as you change the agent. Then repeat the cycle.

The loop runs continuously, so your token savings stay proven and under control as your agentic workload grows.

**Deploy the framework with the AWS CDK**

The framework is released under the [Apache 2.0 license](https://github.com/awslabs/agent-tokenomics-framework/blob/main/LICENSE) and deploys with the AWS CDK into your own AWS account — the deployed solution runs entirely in-account, with nothing centrally hosted. You’ll need:

- An AWS account, with AWS CLI v2 installed and authenticated.
- Amazon Bedrock model access for Claude Sonnet 5.5, Claude Haiku 5.5, and Amazon Nova Lite.
- Python 3.12+, Node.js 20.19+ or 22.12+ (with npm), and a running container runtime (Docker, Finch, or Podman) to build the ARM64 agent images.

Deployment is fully automated:

```bash
git clone https://github.com/awslabs/agent-tokenomics-framework
cd agent-tokenomics-framework
bash scripts/deploy-all.sh
```

deploy-all.sh checks these prerequisites, prompts you to select a supported AWS Region (US East (N. Virginia), US East (Ohio), or US West (Oregon)), bootstraps the AWS CDK if needed, sets up your environment, and deploys both planes end to end. The [README](https://github.com/awslabs/agent-tokenomics-framework#deploy) has the full step-by-step deployment instructions, and the developer guide covers the technical details.

When you’re done exploring, remove all the resources the framework deployed to avoid incurring future charges:

```bash
cd agent-tokenomics-framework
bash scripts/destroy-all.sh
```

**Contributing**

The Agent Tokenomics Framework is intended as an open source reference solution that you can adapt to fit within your own agentic workload. Contributions and feedback are welcome — see [CONTRIBUTING.md](https://github.com/awslabs/agent-tokenomics-framework/blob/main/CONTRIBUTING.md) in the repository. Areas where contributions are especially valuable:

- Additional tokenomics techniques and control plane features.
- Support for additional agent SDKs beyond [Strands](https://strandsagents.com/).
- Bedrock model-specific optimization patterns.
- Agent Skill support for more AI coding tools.

**What partners are saying**

*“At SourceFuse, we’ve learned that token optimization starts with architecture. Through deterministic workflows and targeted agent execution, we’ve avoided 30,000–45,000 tokens per run and reduced revision token usage by 70–80% in specific workflows. AWS’s Agent Tokenomics Reference Architecture reinforces this approach by bringing optimization, governance, and observability together.”*

***— Samarpan Bhattacharya, Vice President – Application Development and SaaS, SourceFuse***

**Conclusion**

Today, we introduced the Agent Tokenomics Framework, an open source reference implementation that helps you optimize, govern, and visualize the token cost of your agentic AI workloads on Amazon Bedrock AgentCore across four core components: a **sample application plane** that implements the token optimization patterns and enforces limits; a **control plane** that operates the tokenomics design patterns and best practices implemented in the application plane; a **Tokenomics Advisor** that recommends which patterns to implement and how to optimize token cost; and an **Agent Skill** that builds the patterns into your code from the start.

Together, they give you a repeatable way to optimize, control, and explain token cost as your agents move from pilot to production.

To get started, clone the [GitHub repository](https://github.com/awslabs/agent-tokenomics-framework), deploy the solution, and adopt the tokenomics patterns and control plane capabilities in your agentic AI workloads. If you build something new on tokenomics in your agentic workloads, we would love to see it. Open an issue or a pull request.
