# The next hard problems in software engineering

Berreta Futura · 2026-12-06 · ARTICLE · Zach Lloyd

[Article](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

- [Code review and verification](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-code-review-and-verification)
- [Long horizon tasks](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-long-horizon-tasks)
- [Value metrics](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-value-metrics)
- [Self-improvement](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-self-improvement)
- [Security and safety](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-security-and-safety)
- [Team-centric](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-team-centric)
- [Determinism vs. orchestration](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-determinism-vs-orchestration)
- [Expanding into the product and business cycle](https://berreta.franleplant.com/027/the-next-hard-problems-in-software-engineering/#section-expanding-into-the-product-and-business-cycle)

Warp has spent six years building for developers. The mission hasn't changed, but the product has: a re-imagined terminal, then the first agentic development environment, now an open infrastructure platform for building software factories. I'd be lying if I said it has not been a roller coaster. The goal for 2027 is more automation and higher throughput without shipping slop. That means solving eight problems: trusting agent work, long horizon tasks, value metrics, self-improvement, security, team ownership, the balance between determinism and orchestration, and the move into product and business work. All of these will be solved in 2027, though some require culture and process changes that I suspect will take a bit longer.

## Code review and verification

The biggest blocker right now is a lack of trust in agentic work. Agent PRs pile up waiting on human review.

I see two solutions coming. The first is risk-graded review: low-risk changes merge without a human, medium-risk changes need one reviewer, and so on. Eval the grader's calls after the fact and adjust it as models and context improve. Risk is business dependent, so there is no universal solution, only a framework for defining your own.

The second is better verification. Agents will keep writing tests, but they will increasingly show their work through computer-use videos and screenshots. At Warp, every user-facing change now comes with an agent-generated video. Teams should also build harnesses that were infeasible before, such as programs that run a feature through every possible type of input. Ask what you would do to ensure quality if you had no limits on writing test harnesses.

## Long horizon tasks

Developers will guide agents at the project level and leave the decomposition into small tasks to an orchestrator. The more an agent works without oversight, the more it costs when it builds the wrong thing, so measure these tasks carefully. Human gates and checkpoints will be a big part of the solution.

## Value metrics

As early as possible in 2027, every team should have a closed loop: record all agent conversations and define the factory as code, so you know its state for every run. Track throughput, cost, defect rate and the DORA metrics. I predict innovation on value: agents judging how much customer value a change added or removed, instead of hill-climbing on PRs shipped.

## Self-improvement

By the end of 2027, software factories will be self-improving. After every defect they will run a retro and close the hole that let it through. When a new model or harness comes out, they will benchmark it and reroute requests. The prerequisites are a factory defined as code, a record of past runs, and online evals. With those in place, agents can propose changes to the code that defines them and A/B test the results.

## Security and safety

Move agents off laptops into cloud sandboxes, then lock the sandboxes down: no long-lived secrets, no exfiltration to the open internet, full audits, human gates to escalate privileges. It should always be clear whether an agent or a human took an action. Agents should also do security work: reviewing new code, blue teaming, tracking CVEs, managing the supply chain.

## Team-centric

When everyone builds their own setup, agent use becomes too hard to measure, improve and secure at scale. Coding agents will become team-owned infrastructure, a layer on top of CI/CD, running in the cloud and defined in code. I expect growing pains, but I would be very surprised if they were still viewed as individual devtools by the end of 2027.

## Determinism vs. orchestration

Pure orchestration lets agents invent a different process for every project, which is hard to track and improve. A rigid waterfall forces models into a workflow that may not fit the job. I predict something in between: rough guardrails and human checkpoints, with as much room for agentic intelligence as possible. That is how the best human teams work. I think a schema-based approach has an advantage here, and it's the one we've taken at Warp.

## Expanding into the product and business cycle

Agents will gradually move from building features to suggesting, defining and testing them based on customer signals. How well this works depends on getting reliable value metrics beyond PRs shipped. Agents need to understand the problem, whether their code solved it, and something of taste and user empathy. This is a tricky problem. Some of it will end up in models; much of it means adding business context to your factory and measuring against value.

By the end of next year, software development will once again look radically different.

## Original sources

- [The next hard problems in software engineering](https://x.com/zachlloydtweets/article/2128190678521860411) · 2026-12-02
