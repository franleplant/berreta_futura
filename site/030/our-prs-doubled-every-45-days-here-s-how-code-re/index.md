# Our PRs doubled every 45 days. Here’s how code review kept up.

Berreta Futura · 2026-12-14 · ARTICLE · Mohamed Hegazy

[Article](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

- [The problem](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-the-problem)
- [A tunable approval policy](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-a-tunable-approval-policy)
- [Learning from outcomes](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-learning-from-outcomes)
- [Making green mean something](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-making-green-mean-something)
- [Deciding what needs a human](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-deciding-what-needs-a-human)
- [The outer loop](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-the-outer-loop)
- [Team policies](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-team-policies)
- [From approval to merge](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-from-approval-to-merge)
- [Results for developers](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#section-results-for-developers)

From June to October, across the Claude Code CLI and the Claude web, desktop and mobile apps, we landed more than seven times as many changes while our revert rate fell by about two thirds. PRs were doubling roughly every 45 days, and no process that needs a human to look at everything can keep that pace. So we built a deterministic approval policy, trained our reviewer on real incidents instead of review comments, let a classifier decide which changes need a person, and watched outcomes daily to make sure quality held. By early November, 96% of changes landed with one human or fewer, and about a third with none, where policy allows.

## The problem

We opened PRs faster than we could clear them. Some teams stamped each other's changes in Slack channels; others held the line and sat on weeks of backlog.

This is not unique to us. A Harvard study of 655 firms found coding agents raised PR counts while time to approval went up, and 79% of those firms already used AI code review. In my experience, an AI reviewer alone is not enough. If a person still has to approve every change, people are still the limit.

## A tunable approval policy

We replaced a tangle of bots and workflows with Claude Approvals, now in beta: a deterministic system that runs checks on every change and decides who must approve it. It is fine-grained. Classifiers detect what kind of change is being made to a file, and policy applies on top of that.

It also detects whether a PR's intent or shape has changed enough to need reapproval. You can approve, leave comments, and trust the PR to land as long as later changes stay within your comments and add no risk or scope.

## Learning from outcomes

Review comments are subjective and inconsistent, so we built our eval on outcomes instead, which usually have a single source of truth. From the last 12 months we collected incidents traced to their causes, trending GitHub issues, every revert, fix-forwards, and failed CLI canary promotions.

## Making green mean something

We optimized Code Review on that set. By the end of September it caught close to 80% of the real incidents in our eval.

We also cut review rounds from both sides. We made our coding standards clearer so Claude gets it right the first time, and made the reviewer give fewer, more useful comments: it skips drafts, flags a pattern once, ignores nits and pre-existing issues, and in later rounds looks only at new changes.

## Deciding what needs a human

Our first classifier, a multi-vector decision tree, had fine recall and poor precision; it flagged too many safe changes. What worked better was simpler: describe the system, where its risks lie and where fixes are costly, then ask the model whether a change needs human input. We tuned and tested this on historic data with a held-out set before enabling it.

Lower-risk changes with green signals land with one human, usually the person who asked Claude to build them. The rest need two.

To get to zero, we asked why each risk level existed. Some risk is inherent: billing, user data, security, login, credentials. Some paths always need a person for compliance. Most changes touch none of these, so there we allowed zero-human landing, with a monitor that fires when target metrics go off the rails.

Where we couldn't make that call, the design usually needed revisiting. The CLI startup path is an example: a crash before auto-update is far costlier than a later bug, and loading most components at startup made most code risky. We shrank startup to the minimum needed and handle exceptions normally after that.

Tools were only part of it. Even after zero-approval was allowed, people kept requesting reviews and blocking their own changes. Trust took time.

## The outer loop

Every day we look at reliability, incidents, bugs and reverts, compare them against eval baselines, and update our classifiers when something drifts. This loop held our quality invariants and built trust with our engineers.

Over the last three months, Claude chat API availability went from 99.76% to 99.988%, and Claude Code API from 99.82% to 99.985%. Many teams worked on that; the point is that landing more changes did not get in its way.

## Team policies

One cross-cutting policy was too strict or too loose, because a CLI, a desktop app and a backend service carry different risks. We now have a default policy that teams override through nested policy files, while changes to any policy or classifier follow the same central process. Teams have written classifiers for risk, architectural invariants, decisions that need a human, and break-glass incident response. Our security team uses a variant to land large batches of vulnerability fixes quickly.

## From approval to merge

PR Steward, now in beta, gets approved PRs ready to land. It resolves merge conflicts and fixes failing tests, but is designed not to approve or merge anything itself. When main breaks, it waits for the fix and then updates branches. How we optimized land and release flows will be a follow-up post.

## Results for developers

For claude.ai on the web, median times:

| | About three months ago | Early November |
| --- | --- | --- |
| Waiting for approval | 5 hours | 2 hours |
| Landing to production | 11 hours | 4 hours |
| First push to production | 21 hours | 8 hours |

Approvals is one part of that; continuous deployment and faster, more reliable review are too. Engineers now spend their review time on whether the problem and approach are right. We do not trust any single piece to do everything. We test each through evals and historic data, and put a guard around every part.

Figure · [Merged changes per week rose from 3,099 in the week of June 1 to 38,876 in the week of November 9; the week of July 27 is left out because its data is incomplete.](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#figure-figure-1)

Figure · [The 95th percentile of review rounds per merged PR peaked near 16 in late August and fell to about 7 by November 2, while median time to land fell from about 12 hours to about 6.](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#figure-figure-2)

Figure · [The share of merged PRs with one human or fewer rose from about 62% in late June to about 96% in early November, while PRs merged a day climbed from under 1,000 to peaks above 5,000.](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/#figure-figure-3)

## Original sources

- [Our PRs doubled every 45 days. Here's how code review kept up.](https://claude.dev/blog/our-prs-doubled-every-45-days/) · 2026-12-08
