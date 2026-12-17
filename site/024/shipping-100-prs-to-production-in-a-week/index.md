# Shipping 100+ PRs to production in a week

Berreta Futura · 2026-11-30 · ARTICLE · Will Larson

[Article](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [The numbers](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#section-the-numbers)
- [The loop](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#section-the-loop)
- [Working it](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#section-working-it)
- [What’s left](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#section-what-s-left)
- [Is CI/CD dead?](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#section-is-ci-cd-dead)
- [Does the number matter?](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#section-does-the-number-matter)

After pushing toward it for some time, I shipped 115 pull requests to production the week of November 9th. Because I'm vain, I'll take the highest seven-day period instead, which peaks at 170. Most were written on `fleet`, Imprint's internal cloud harness. Getting there was a matter of optimizing the same development loop we've always optimized, one bottleneck at a time: deployment, bad context, unstructured issues, laptop-bound agents, approvals, verification, a shortage of easy work, and orchestration. The bottleneck now is hard work.

## The numbers

Of the 170, 17 nuanced and UX-centric PRs were written on a harness running on my laptop, and 153 on `fleet`. About 150 were true production PRs that continuously deployed to production (but didn't necessarily *release*); the other 20 were skills, internal tools, and so on.

Many people in the industry ship far more. What interests me is doing it at a fintech, where reliability, security, and revenue are all critical, and at a company six years old that has had to retrofit its approach at each step.

## The loop

Productivity with AI tooling comes down to the same loop: work, structured issues, pull requests, through to release. We now have many new techniques for optimizing it, and things once unattainable for most companies, such as formal verification, are attainable for anyone willing to make a persistent attempt. Each jump, from 5-10 PRs a week to 20, to 40, to 80-100, came from optimizing a new place in that loop.

## Working it

- **Deployment and release (December/January '26).** We moved to modern CI/CD and feature flags. Without this, we would have never hit the later bottlenecks.
- **Context poison (February '26).** Much of the RFC and PRD context we wanted agents to see was wrong. We moved context into repositories where possible (e.g. terraform for cloud configuration) and refactored Notion to eliminate wholly inaccurate documents.
- **Structured issues (June '26).** We moved the whole company from Jira to Linear.
- **Cloud agents (July to October '26).** Local agents produced more tasks than people could track, and more grooming than expected: merge conflicts, PR comments, CI failures. The first pass of `fleet` was quick; reaching enough polish for real adoption took longer. It had to be *better* than local, through concurrency, running with the laptop closed, MCPs and tools by default, and reacting to events rather than polling.
- **Internal MCP (September '26).** It offers what our configuration UX offers. An agent can pull every value and *propose* updates, but every update is still reviewed and approved by a human with full context.
- **Approvals (October '26).** We use the `small-change` approach for clearly safe changes, and allow some cloud-harness changes to be approved by one person. About half our changes now go through one of these. But I think calling approval the bottleneck was a bit of a misread: the bigger problem was PR quality.
- **Verification (October '26).** Agents' PRs were hard to approve because they didn't fully verify their work, or it was ambiguous what they had verified. We adopted pieces of poteto's pstack, including its formal verification approach. I now largely review verification files and decide from them whether a PR needs closer review.
- **Running out of easy work (October-November '26).** Verification got fast enough that I ran out of *easy* work. We added loops (maintaining verifications, reviewing launches, checking new errors, pruning stabilized flags), the software-factory pattern, and events that create work: static analysis findings, error logs, support calls, and a `distress` tool that lets the harness flag problems. Much of this is work we trained ourselves to stop thinking about because its return on attention was too low. That's no longer true.
- **Orchestration (November '26).** What got me past 100 was `/my-open-work`, a skill I run once or twice a day. It pushes the harness to recover from failures, schedules new issues, steps me through open questions, and finds changes needing my review. I imagine in a month or two this will be automated for all of us every morning, but we're still feeling through the nuances by hand.

## What's left

The biggest problem now is accelerating hard work: partner needs, member experience, fintech nuances, where the industry is moving. A year ago the bottleneck was development bandwidth; that's not true today. We're experimenting with the Explorer pattern.

Our three biggest bottlenecks are accelerating hard work, extending verification to more complex work (for instance, a reusable tool for simulating feature flag changes instead of one-off shims), and orchestrating without human involvement, such as running `/my-open-work` automatically each morning. I'm certain we'll make substantial progress over the next month, and more by year's end. The bottleneck has continued to move over the year, and I'm sure it'll move again.

## Is CI/CD dead?

Maybe, I guess. I don't see much evidence yet. Perhaps at 1,000s of PRs per engineer per week, but I'm skeptical for software like Imprint's, which carries correctness, security, compliance, and partner integration demands, and must remain comprehensible to the people who rely on it. This isn't a hard refutation. Best practice shifts so quickly that I suspect everything we do today is long-term wrong.

## Does the number matter?

No, not really. Merged PRs per week is a number that **asks** questions, not one that **answers** them. Many of my PRs are much simpler than those of our senior-most engineers. That doesn't disprove that merging 50x our p50 PRs per engineer per week from a year ago is a fascinating sign of how software development has changed.

Figure · [Weekly commits through 2026, split into authored (solid blue) and co-authored (orange hatched) bars, holding steady around 20-40 per week until a sharp climb starting in September that spikes past 110 in November](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#figure-figure-1)

Figure · [The development loop from work to structured issues to pull requests all the way through release](https://berreta.franleplant.com/024/shipping-100-prs-to-production-in-a-week/#figure-figure-2)

## Original sources

- [Shipping 100+ PRs to production in a week](https://lethain.com/passing-100-prs-in-a-week/) · 2026-11-22
