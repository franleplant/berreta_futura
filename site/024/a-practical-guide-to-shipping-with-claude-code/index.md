# A practical guide to shipping with Claude Code

Berreta Futura · 2026-11-30 · ARTICLE · Addy Osmani

[Article](https://berreta.franleplant.com/024/a-practical-guide-to-shipping-with-claude-code/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [Review before you push](https://berreta.franleplant.com/024/a-practical-guide-to-shipping-with-claude-code/#section-review-before-you-push)
- [/ship and /steward](https://berreta.franleplant.com/024/a-practical-guide-to-shipping-with-claude-code/#section-ship-and-steward)
- [Write down what repeats](https://berreta.franleplant.com/024/a-practical-guide-to-shipping-with-claude-code/#section-write-down-what-repeats)
- [Across the team](https://berreta.franleplant.com/024/a-practical-guide-to-shipping-with-claude-code/#section-across-the-team)

After you open a pull request, CI fails, reviews arrive and merges conflict. Claude Ship hands that follow-up to agents: `/code-review` finds bugs, `/ship` opens the PR and works on what comes back, `/steward` looks after a PR you already opened. You can start alone, without admin rights. Write down what repeats in rule files your team reviews. Admins come in only if the team wants this automatic across everyone's PRs. You stay the architect: you decide what to build, how, and the bar for merging.

## Review before you push

If you only do one thing, run `/code-review` on your branch. It checks your commits and uncommitted changes for correctness bugs.

```
/code-review high 1234       # review PR 1234 at high effort
/code-review --fix           # apply the findings to your working tree
/code-review --comment 1234  # post the findings on the PR
/code-review ultra           # run a deeper review in the cloud
```

Effort runs from low to max; higher shows more findings, including less certain ones. Ultra runs in the cloud, needs a claude.ai login and can be billed separately. Edits from `--fix` during a background review may escape `/rewind`, so commit first. Local review reads `CLAUDE.md`, not `REVIEW.md`. Run it a few times to learn what it catches and where it's wrong.

## `/ship` and `/steward`

With no PR yet, `/ship` commits your changes as if you'd run `git add -A`, pushes, opens the PR as you, reviews it, fixes findings it judges valid, then watches the PR for up to seven days, working on failing checks, conflicts and comments. Run `git status` first. It won't commit files that look like secrets or that set rules (`CLAUDE.md`, `REVIEW.md`, `.claude/`, `.github/`), and in a public repository it commits nothing for you.

The watch runs as you, on your machine, on your quota. Closing your laptop stops it. Outside auto mode it stops at every prompt; it won't run in bypass-permissions mode or, on Windows, at all. Give it its own checkout.

**Only run the watch on a repo where you trust everyone who can land changes on the base branch.** It merges the base in and runs your tests under your credentials. Claude is told never to merge and can't force-push in unattended turns, but auto-merge could still let a fix trigger a merge, and git hooks don't run on its commits.

`/steward 41` runs only the watch, without a review. It suits red checks and conflict loops, not design debates; those are yours. Either way, Claude makes small changes, escalates redesigns and unresolved security issues, and stops after three pushes on one issue.

## Write down what repeats

Conventions go in `CLAUDE.md`; review rules in `REVIEW.md`; how to start and exercise the app in `.claude/skills/verify/SKILL.md`; how PRs here are looked after in `.claude/skills/steward/SKILL.md`. Our bar: a pattern must repeat on at least two PRs, and a person approves the rule. Delete rules too. Anyone who can merge can edit the steward file, so review it like CI.

## Across the team

Ask admins for one repository, a few volunteers and a limited trial. Agree on budget, protect the default branch, enable Code Review, enable PR Steward in Manual mode, and add an observe-mode policy in `.claude/approvals.yml`, cleared with an Owner. In observe mode Claude approves nothing; the check reports what it would have decided.

Keep the `advisory: [claude/code_review]` line, or automatic reviews stop. An override that lets a passing review lower requirements starts billing Code Reviews even in observe mode, and text in a PR can sway that review. Observe mode is only worth it if you watch it: after a week or two, compare its decisions with your reviewers', and fix the cases where it would have approved but reviewers asked for changes.

Claude's approvals count as real GitHub approvals. Before enforcing, give paths that always need a person a rule with no override, remove `mode: observe`, rerun approvals on open PRs, and have an admin make the check required. Keep your existing tests, scanners and reviewers.

The person who called the agent is responsible for the change, as if they typed it themselves.

## Original sources

- [A practical guide to shipping with Claude Code](https://claude.dev/blog/the-work-after-you-open-a-pr/) · 2026-11-24
