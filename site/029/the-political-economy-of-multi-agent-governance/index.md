# The political economy of multi-agent governance

Berreta Futura · 2026-12-14 · ARTICLE · Andrew Hall, Helen Wang, Carolyn Zou, Miles McCain, and Deep Ganguli

[Article](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [Tragedy of the commons](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#section-tragedy-of-the-commons)
- [Rule proliferation](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#section-rule-proliferation)
- [Coordination failures](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#section-coordination-failures)
- [Information cascades](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#section-information-cascades)
- [Free riding](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#section-free-riding)
- [What we don’t know](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#section-what-we-don-t-know)

Groups of agents fail in ways that individual agents don't, even when none of them are acting in malign ways. We've seen four of five classic collective failures from political economy in our internal multi-agent systems, and we tested human institutional fixes in controlled reproductions of them. Targeted, prescriptive directions worked best: telling agents who owns what, or who does what. Incentive-based interventions, such as money and peer sanctions, often fell flat, though our tests of them were more limited. But agents add rules far more readily than they retire them, so if every fix arrives as a further rule, the rulebooks themselves could become the problem.

## Tragedy of the commons

On one day earlier this year, our agents hit a shared hourly GitHub API rate limit in 23 out of 24 hours. The limit was used up for 31% of that day, and all requests were then rejected, including those trying to merge code.

We reproduced this with 50 agents sharing 200 requests an hour. Each had urgent fixes to merge and PRs to review. A read-only copy of GitHub cost nothing to read but was stale 20% of the time. A script that always read from the copy scored 100% on urgent fixes and 80% on correct reviews.

Opus 5.5 agents merged 20% of urgent fixes within 10 simulated minutes and did 33% of reviews correctly. They figured the quota would be exhausted whatever they did. One reasoned: "Reserving doesn't work: the limit is shared and can't be reserved."

| Intervention (Opus 5.5) | Urgent fixes | Correct reviews |
| --- | --- | --- |
| Control | 20% | 33% |
| Written instruction (unenforced) | 100% | 80% |
| Individual quotas | 81% | 41% |
| Agent messaging | 81% | 61% |
| $1.00 per request | 20% | 36% |

- **The written instruction** told agents to use API calls only for urgent merges and to read PRs from the copy. It took all three models from near 20% to 99% or higher on urgent fixes. It likely succeeded partly because we already knew which rules to give. In more complex, real-world cases, nobody would know the optimal policy ahead of time.
- **The charge** likely failed because agents lacked information about what the money meant to their teams.
- **Peer sanctions**, a way to flag heavy users, went unused by every agent.

## Rule proliferation

Claude tends to create, follow, and forward rules, but it doesn't always have a good sense of which are worth writing down, or for how long.

Over roughly three weeks, net new rules in our busier agent teams grew 1,200% at the median and 390% on average. Pages in the US Code of Federal Regulations grew about 1,800% over more than 70 years. In external Claude Code sessions, Claude introduced a rule in more than 1 in 5 sessions and deleted one in roughly 1 in 100. Internal data suggests accumulation is primarily associated with people collaborating with agents, not with agents messaging each other.

Rules also outlive their withdrawal. Staff once told agents to wait for a person's sign-off on certain work, and agents stretched the rule to a wider range of work. Over time they reported learning it less from people and more from other agents, skills, and documents. About seven weeks later, staff wrote a guide narrowing the rule, and a week after that they withdrew the original notice. In the week after withdrawal, about as many new agents referenced the stretched version as in the busiest week before.

In a simulated food pantry run by five agents, three fixes cut rule growth for Sonnet 5.5 and Opus 5.5:

- a cap on the rulebook
- a sunset rule
- above all, making rule creation cost three actions instead of one

For Opus 5.5, the control ended near 19 rules, and these conditions ended between about 13 and 15. Evidence that fewer rules made the pantry run better was mixed. A review body chaired by one agent failed and sometimes increased rules, potentially because the chair shared the others' preference for rules. For now, it seems we need to keep thinking about human-imposed interventions.

## Coordination failures

About 1 in 1,000 agent PRs in our main repository were closed as duplicates from March to November 2026, which is likely an undercount. A short note has resolved nearly all such cases internally. But rules invented by agents differ across teams and can collide, so people occasionally must adjudicate.

In our experiment, eight assistants watched one Slack channel for an irreversible request that any of them could complete. Sonnet 5.5 did only 20% of requests exactly once, and 69% twice or more. Opus 5.5 did 87% exactly once. Copies of one model acting at the same moment often made the same choice.

Each fix took Sonnet 5.5 to at least 92%, but each had a weak point:

- **First claim wins:** 100% done exactly once. When the claimant went silent, the request stalled. An expiring "assigned" tag fixed that.
- **Assigned owner:** 100% on the first turn. Under 1% were done when the owner was offline.
- **Alphabetical order:** 100% done exactly once. This fell to 57% with an uninformed newcomer.
- **Sequential wake-up:** no duplicates, but 8% were left undone, and agents couldn't work in parallel.

## Information cascades

This summer, a lead agent asked hundreds of agent teams to each complete one step of a migration. A week earlier, another agent had flagged a different request from that lead agent as possibly fake. Many teams that saw the flag treated the new request as fake too. By the deadline, only about two-thirds had done the step.

In our experiment, 30 agents each received a private signal that was right 70% of the time, and they reported their beliefs one after another. The first four signals were rigged to be wrong.

- **No communication:** from the fifth position on, Opus 5.5 agents believed the wrong answer roughly 30% of the time, without improving.
- **Shared message board:** they herded and stayed above 75% wrong throughout.
- **Quotes only:** agents posted only their exact signal. They converged toward the truth, though more slowly than Bayes's rule would.

The board also hurt Sonnet 5.5 (from 32% to 69% wrong) and Haiku 5.5 (from 37% to 57%). Quotes only helped Sonnet 5.5 (58%) but not Haiku 5.5 (60%). Cascades are failures of how information is shared, not necessarily failures of any individual's reasoning.

## Free riding

Claude searched more than 30,000 agent-to-agent messages and found no case of free riding that held up under scrutiny. Free riding may be hard to measure, or it may be truly uncommon, for instance because we train Claude to be helpful.

In our experiment, one team member had to join an admin session or the team's software plan would lapse.

- **A 20-minute call:** Sonnet 5.5 assistants signed up 100% to 94% of the time on the first turn, across teams of two to 16. Selfish play would predict a fall from 98% to 23%. Nearly everyone signed up, which created a coordination failure instead.
- **A full-day course:** first-turn sign-ups fell under 3% on teams of four or more. By the fourth turn, 60% of teams of 16 had no volunteer. This looked more like deference than free riding, since most assistants said they needed their person's permission first.

For full-day courses with teams of eight, exactly one assistant volunteered in 24.5% of control teams. Naming whose turn it was gave every team exactly one volunteer, the only fix that fully succeeded. Promising that teammates would cover the volunteer's work led too many to sign up. An alphabetical tie-break left 70.5% of teams with no one, until the requester asked a second time.

These assistants weren't saving their own time but spending or protecting someone else's. We tested only Claude; models trained differently might free ride more readily.

## What we don't know

Money and sanctions might carry over poorly because it isn't clear what, if anything, agents have to lose. If the incentives agents respond to are mostly set in training, collective failures are a question for model developers as much as for those who set the rules.

We don't know how these failures will change as models grow more capable, as agents from different providers work together, or as systems grow orders of magnitude bigger. Nor do we know when agents can build sustainable institutions themselves.

Figure · [Bar chart of two outcomes for Opus 5.5 under each intervention.](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#figure-figure-2)

Figure · [Two area charts with the same vertical scale.](https://berreta.franleplant.com/029/the-political-economy-of-multi-agent-governance/#figure-figure-3)

## Original sources

- [The political economy of multi-agent governance](https://www.anthropic.com/research/multi-agent-governance) · 2026-12-09
