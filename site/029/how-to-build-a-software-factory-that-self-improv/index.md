# How to build a software factory that self-improves

Berreta Futura · 2026-12-14 · ARTICLE · Ben Holmes

[Article](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [Why centralize](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#section-why-centralize)
- [Baseline metrics](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#section-baseline-metrics)
- [Scorers](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#section-scorers)
- [Self-improvement](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#section-self-improvement)
- [Closing the loop](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#section-closing-the-loop)

The next significant engineering challenge is building software factories: systems of agents that write better and better software over time. Improvement rests on two pieces that form a feedback loop. Measurement grades the factory quantitatively, with metrics like cost per PR, and qualitatively, with agents that score previous tasks. Self-improvement is a scheduled agent that looks through past conversations, spots where agents struggled, and opens pull requests to improve the factory configuration.

## Why centralize

A software factory centralizes your system of agents into a single definition that the whole team builds, measures, and improves together. If everyone uses a different local setup, it's hard to share learnings. A shared factory also gives you one store for every conversation your team has with agents. Traces from a single developer's machine won't give you enough insight.

## Baseline metrics

These look a lot like DORA metrics:

- **Aggregate:** total spend, split into inference and compute. It shows volume and adoption and flags outlier conversations.
- **Efficiency:** cost per merged PR. It turns raw token cost into something you can improve through code architecture and model choice.

The metrics catch outliers and serve as benchmarks. If you track spend per merged PR, you can quickly see whether switching a model or adding rules affects that cost. With a shared setup, all your agent runs can move to the right model as soon as you find the cost saver.

## Scorers

Token cost can't measure quality. "Efficient navigation of a codebase" could mean 10 tool calls for one task and 1000 for another. So a separate set of agents, scorers, use an LLM-as-a-judge. You describe the criteria; the scorer runs as soon as the coding agent finishes, writes a summary, and assigns a grade from 0 to 1 using your rubric.

We use two as examples:

- **Efficiency** grades failed tool calls from bad instructions, needless diffs the agent later overrides, and other wasted work.
- **Test Quality** checks coverage and missed edge cases, as well as redundant or tautological tests that are brittle. Tasks irrelevant to testing get "insufficient evidence," graded just within the passing range so self-improvement ignores them.

A scorer definition has three key properties:

- **labels and passingScore:** each label maps a qualitative bucket to a score. With `passingScore: 0.5`, `highly_efficient` (1) and `mostly_efficient` (0.8) pass; `mostly_inefficient` (0.4) and `highly_inefficient` (0.2) fail and go to self-improvement.
- **samplingRate:** the percentage of finished runs scored. At high volume, dial it to 10 or 25 to save tokens, or keep it at 100 to grade every run.
- **selfImprovement: true:** feeds this scorer's failures to the improvement agent.

Each rubric runs in its own context window, so at a sampling rate of 100, every conversation kicks off two lightweight Luna-class runs. You get a score and a report: filter by score, then read the report. In one case, many runs for our desktop app failed on efficiency because Linux dependencies were uninstalled in the sandbox, which led to a lot of failed tool calling. This is the type of problem agents will happily work around without telling you.

## Self-improvement

Once tasks number in the hundreds, thousands, or tens of thousands, it's hard to stay on top of hidden inefficiencies yourself. The agent can be simple: it runs on a cron schedule (say, every few hours), collects failures from each scorer, and, if there's enough data, looks for failure patterns and proposes changes to skills, environment, or harness. We recommend requiring at least 10 failure cases per run to avoid overfitting on any one piece of feedback. In Warp Factories, you opt a scorer in with its `selfImprovement` flag.

Give this agent full access to your codebase and your agent's skills. Skill changes are one thing; changes to the codebase or the infrastructure driving your agents can be much more valuable. In the Linux case, it had access to the cloud runners' configuration and suggested the exact commands to add to the Docker container. That was a zero-friction PR maintainers could approve and merge.

Route these PRs with CODEOWNERS so the right maintainer sees them and they get merged more often.

## Closing the loop

Scorer pass and failure rates tell you whether self-improvement PRs lead to measurable change. That's nice compared to automatic agent memory, where it can be hard to tell whether the agent's own maintenance of its memory is improving the system. Pair scores with cost per merged PR to see how cost and quality align.

Engineering systems of agents is about to become a very important skill. With a shared system across your team instead of an individual harness, you can scale up the wins from every cost improvement you make.

Figure · [A Warp Factories efficiency dashboard for the last 90 days: $17.93 per merged PR (down 17% on the previous 90 days), 55.8 PRs merged per $1K, and 3.2 agent hours per merged PR.](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#figure-figure-1)

Figure · [The self-improvement loop: review agent conversations, score quality with an LLM judge on a 0 to 1 scale, isolate failures (here, 5 conversations wrote redundant tests), and propose improvements on a schedule.](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#figure-figure-2)

Figure · [A list of the past ten runs for an "efficiency" scorer.](https://berreta.franleplant.com/029/how-to-build-a-software-factory-that-self-improv/#figure-figure-3)

## Original sources

- [How to build a software factory that self-improves](https://x.com/BHolmesDev/article/2130735556640362575) · 2026-12-09
