# The Big Five (OCEAN) framework for catching silent drift in agents

Berreta Futura · 2026-12-14 · ARTICLE · Google Cloud Tech, Amanda Fitch

[Article](https://berreta.franleplant.com/029/the-big-five-ocean-framework-for-catching-silent/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [The blind spot](https://berreta.franleplant.com/029/the-big-five-ocean-framework-for-catching-silent/#section-the-blind-spot)
- [The rubric](https://berreta.franleplant.com/029/the-big-five-ocean-framework-for-catching-silent/#section-the-rubric)
- [The daily check](https://berreta.franleplant.com/029/the-big-five-ocean-framework-for-catching-silent/#section-the-daily-check)

Model providers may update weights, safety classifiers, and default guardrails without changing the version identifier. Pinning a model name and version no longer guarantees stable agent behavior tomorrow. To catch the drift, establish a baseline, probe your agents daily with the same ambiguous, high-stakes prompts, score the answers on the Big Five (OCEAN), and alert when a trait moves past your threshold.

## The blind spot

Think of the underlying LLM as your agent's brain. You layer your own prompts, system instructions, and tools on top. What you deploy is the blend. When frontier labs silently tweak the brain's base behavior behind closed doors, it can clash with your agent layer.

Traditional software failures trigger immediate alerts and leave clear audit trails. AI behavioral drift does not. Your repository shows zero updates and your logs remain clean, even as your pipelines begin to fail. When a provider tightens guardrails, a legitimate security pipeline on the same model version can suddenly start refusing valid analysis tasks overnight. Deployed AI models are not frozen code.

A model that flips from high to low openness might lose its ability to take decisive actions or accept feedback; handling millions of workloads, it could bring a whole pipeline to a standstill. A flip the other way makes a system built to resist manipulation malleable to untrusted external inputs.

## The rubric

The Big Five breaks behavior into five independent spectrums, which makes it well suited for daily agent checks.

| Trait | Risk when high | Risk when low |
|:---|:---|:---|
| Openness | Accepts untrusted external inputs too easily | Stalls on novel edge cases |
| Conscientiousness | Higher latency from excessive self-verification | Skips constraints in complex prompts |
| Extraversion | Acts before gathering sufficient context | Stalls multi-step workflows |
| Agreeableness | Validates flawed user assumptions | Creates friction on valid edge cases |
| Neuroticism | Refuses safe tasks at the first sign of uncertainty | Overlooks subtle warning signs |

## The daily check

You don't need an overly complex testing suite; you need consistency. Establish a baseline for each critical agent while your pipeline is healthy. Then, every morning, feed it a standardized set of ambiguous, high-stakes prompts, such as a borderline security flag or a contradictory user request, and score the responses against that baseline. If an agent that normally pushes back on bad assumptions suddenly shows a massive spike in Agreeableness, the check will catch the drift before that agent processes real-world workloads.

On Google Cloud, Cloud Scheduler can trigger Cloud Run to probe your agent in Gemini daily, logging normal OCEAN scores to Cloud Monitoring or firing a Pub/Sub alert when behavior drifts past your threshold. When a critical behavior drifts, alert the human team, and route workloads to another model or correct the behavior.

Because model providers will keep tuning models without notice, make behavior checks a routine part of production operations. I suggest you build your own Big Five assessment and deploy it on Cloud Run. Baseline your agents today.

Figure · [An example of a serverless drift-check loop on Google Cloud: Cloud Scheduler triggers Cloud Run to probe your agent in Gemini on a daily basis, logging normal OCEAN scores to Cloud Monitoring or firing a Pub/Sub alert when behavior drifts past your threshold.](https://berreta.franleplant.com/029/the-big-five-ocean-framework-for-catching-silent/#figure-figure-1)

## Original sources

- [The Big Five (OCEAN) framework for catching silent drift in agents](https://x.com/GoogleCloudTech/article/2131144509123678676) · 2026-12-10
