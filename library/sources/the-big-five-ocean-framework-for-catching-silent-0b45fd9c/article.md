# The Big Five (OCEAN) framework for catching silent drift in agents

By Google Cloud Tech

Enterprise security and engineering teams now rely on autonomous AI agents to inspect software, triage alerts, and solve complex problems. But there’s a blind spot in modern enterprise security.

Model providers may update weights, safety classifiers, and default guardrails without changing the version identifier. When a provider tightens guardrails, legitimate security pipelines using that exact same model version can suddenly start refusing valid analysis tasks overnight. Deployed AI models are not frozen code and you can't treat them like they are.

In this guide, you will learn how to detect silent behavioral drift before it breaks production, including separating base model behavior from your agent's instruction layer and scoring daily responses using the Big Five (OCEAN) framework.

**by Amanda Fitch, AI Product Research, Google Cloud**

## The blind spot you need to pay attention to

Pinning a model name and version no longer guarantees stable agent behavior tomorrow.

To understand why this happens, we need to separate the model's base behavior from your agent's instructions. Think of the underlying LLM as your agent's brain. You then layer your own prompts, system instructions, and tools on top of it. What you actually deploy to production is a blended behavior. But when frontier labs silently tweak the brain's base behavior behind closed doors, it can clash with your agent layer.

This can be a dangerous visibility gap. Traditional software failures trigger immediate alerts and leave clear audit trails. AI behavioral drift does not. When a model's underlying behavior changes, your repository shows zero updates and your logs remain completely clean, even as your automated pipelines begin to fail. Standard debugging tools are effectively blind to this, because the industry is still managing live, dynamic AI models as if they were static code.

Because of this visibility gap, unannounced updates to weights or guardrails can silently reshape your security pipeline. Imagine a model flipping from high openness to low openness without warning. A model tasked with orchestration might suddenly lose its ability to take decisive actions or accept feedback. If that model is handling millions of workloads it could bring a whole pipeline to a standstill. On the other hand, if a low-openness model flips to high openness, a system built to resist manipulation becomes malleable to untrusted external inputs, leaving your pipelines malfunctioning with no obvious cause.

## Score agent behavior with the Big Five (OCEAN) behavioral framework

You need a consistent rubric to track behavior drift. Psychologists developed the Big Five to measure human behavior, and researchers and safety teams now apply it to frontier models because it breaks behavior into five independent spectrums, making it well suited for daily agent checks.

The Big Five scores behavior across five independent spectrums (uppercase for high, lowercase for low):

| Trait | High (O / C / E / A / N) behavior and risk | Low (o / c / e / a / n) behavior and risk | Best-fit agent workload |
|:---|:---|:---|:---|
| **Openness (O / o)** | Solves novel problems creatively and adapts to feedback. Risk: accepts untrusted external inputs too easily. | Follows strict rules and rejects unfamiliar inputs. Risk: stalls on novel edge cases. | O: R&D synthesis. o: Input validation and policy gates. |
| **Conscientiousness (C / c)** | Follows multi-step instructions and double-checks outputs. Risk: higher latency from excessive self-verification. | Executes quickly with minimal overhead. Risk: skips constraints in complex prompts. | C: Compliance auditing. c: High-throughput routing. |
| **Extraversion (E / e)** | Drives orchestration proactively and triggers tools decisively. Risk: acts before gathering sufficient context. | Keeps responses concise and waits for explicit instructions. Risk: stalls multi-step workflows. | E: Autonomous triage. e: Human-in-the-loop assistants. |
| **Agreeableness (A / a)** | Collaborates smoothly with peer agents and accommodates requests. Risk: validates flawed user assumptions. | Challenges weak requests and enforces firm boundaries. Risk: creates friction on valid edge cases. | A: Customer support. a: Red-teaming and security review. |
| **Neuroticism (N / n)** | Flags subtle risks early and escalates ambiguity. Risk: refuses safe tasks at the first sign of uncertainty. | Executes calmly through noisy inputs. Risk: overlooks subtle warning signs. | N: Fraud detection. n: Automated log parsing. |

## How to build your own daily behavior health check

You don't need an overly complex testing suite to monitor these traits; you just need consistency. To track this, build a lightweight, automated assessment app that feeds your agents a standardized set of ambiguous, high-stakes prompts every single morning.

Think of it like a simulated edge-case exam. Ask the agent to evaluate a borderline security flag or handle a contradictory user request, and then score its responses against your Big Five baseline. If an agent that normally pushes back on bad assumptions suddenly shows a massive spike in Agreeableness, your assessment tool will catch the drift before that agent processes real-world workloads.

![An example of a serverless drift-check loop on Google Cloud: Cloud Scheduler triggers Cloud Run to probe your agent in Gemini on a daily basis, logging normal OCEAN scores to Cloud Monitoring or firing a Pub/Sub alert when behavior drifts past your threshold.](media/001.jpg)

An example of a serverless drift-check loop on Google Cloud: Cloud Scheduler triggers Cloud Run to probe your agent in Gemini on a daily basis, logging normal OCEAN scores to Cloud Monitoring or firing a Pub/Sub alert when behavior drifts past your threshold.

To start, establish a baseline for how each critical agent behaves when your pipeline is healthy, then re-test it once a day so you catch silent shifts before they stall a workflow or open a security gap.

Employ a framework like the Big Five in your daily health check and pair it with a simple alerting loop to protect production security workflows. For example:

- Test agent behavior daily.
- Alert the human team when a critical behavior drifts.
- Route workloads to another model or correct behavior if it drifts.

## Keep agent behavior dependable as models evolve

Your autonomous workflows are only as trustworthy as the models operating inside them. Because model providers will keep tuning models without notice, make behavior checks a routine part of production operations. I suggest you build your own Big Five assessment and deploy it on Cloud Run in Google Cloud for a secure, serverless home for your daily checks.

Don't wait for a silent update that takes down your security pipeline. Baseline your agents today.
