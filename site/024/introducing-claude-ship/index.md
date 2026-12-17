# Introducing Claude Ship

Berreta Futura · 2026-11-30 · ARTICLE · Anthropic

[Article](https://berreta.franleplant.com/024/introducing-claude-ship/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [Why we built it](https://berreta.franleplant.com/024/introducing-claude-ship/#section-why-we-built-it)
- [Three agents, one pull request](https://berreta.franleplant.com/024/introducing-claude-ship/#section-three-agents-one-pull-request)
- [Two ways to start](https://berreta.franleplant.com/024/introducing-claude-ship/#section-two-ways-to-start)
- [In practice](https://berreta.franleplant.com/024/introducing-claude-ship/#section-in-practice)
- [Cost and limits](https://berreta.franleplant.com/024/introducing-claude-ship/#section-cost-and-limits)

Claude Ship, available today in beta, can review pull requests, fix them, and decide what's ready to merge based on policies each team sets. Teams stay in control of where it runs and which changes need a person. The goal: ship code as fast as teams write it. It's for Claude Team and Enterprise plans on GitHub, it's billed on tokens, and it uses AI, so it may miss bugs, security vulnerabilities, or other issues.

## Why we built it

A developer opens a pull request and starts on the next thing. Then the review comes back. They stop, dig back into the old code, push a fix, and wait for the review to run again. Then they go find someone to approve it.

There's a good reason it works this way. Most teams want a person to approve every change, and that's easy when people write every line. But a lot of developers build with agents now. On the Claude Code team, Claude writes most of our code, and we wanted everything after the PR to move that fast too.

## Three agents, one pull request

**Code Review** (generally available) reviews a PR against the codebase through multiple lenses, adversarially verifies its findings, categorizes them, and posts them. Each repository gets Quick, Standard, or Deep. On the Claude Code team, where Claude's review is one layer of a broader process, merged PRs more than doubled from June to September while the share reverted fell by more than 40%.

**PR Steward** (beta) works to keep a PR green. It takes on failing CI checks, merge conflicts, and feedback from Code Review, other review tools, or teammates. It's designed not to approve or merge. After every push, it comments with what it changed and how to undo it. Comment `@claude` to steer it, or `@claude stop` to have it step back.

**Claude Approvals** (beta) applies an approval policy the team writes as a file in the repository, like a smarter CODEOWNERS. A person still decides; the policy says which person, or whether Claude may. It can approve routine changes on its own if the policy allows, or require human sign-off. Signals can include Code Review findings or the team's own classifiers written in natural language. For most customers, we recommend starting in observe-only mode, before configuring branch protection to require its green light.

## Two ways to start

**Developers** run `/ship` in Claude Code when a change is ready. Claude pushes it, opens the PR, reviews it, and works on feedback and failing checks. What can merge depends on the developer's permissions and the repository's branch rules. It's rolling out in Claude Code and the desktop app starting today.

**Admins** turn it on one repository at a time, and developers don't need to invoke `/ship`. Admins enable Code Review and PR Steward per repository. Claude Approvals starts when a policy file is on the default branch, and an admin can turn it off. Admins set the review level, when reviews run, and spend limits. It works with existing branch protection and required checks.

## In practice

A customer was confused because our Analytics API docs implied an Admin key could pull Pro and Team usage. A PM asked Claude Tag whether a fix was in flight, and it opened one. Code Review found nothing blocking, a docs reviewer signed off, Claude Approvals passed, and the fix merged that same evening.

One customer, Vatsal Bhatt, Director of Engineering: "We keep a human in the loop, and the human's time now goes to the changes that need it."

## Cost and limits

Usage is billed on tokens, so turning it on can add to costs. The amount depends on the number and size of PRs, the review level, how often reviews run, and how much work PR Steward does. Admins can set spend limits for Code Review and PR Steward. Claude Approvals has no base charge, but classifiers in a policy are billed on their tokens, and a policy that uses Claude's review triggers a billed Code Review, even in observe mode. Running `/ship` counts as regular Claude Code usage.

It isn't available to organizations with Zero Data Retention, the HIPAA configuration, or customer-managed encryption keys.

Eligible Claude Enterprise organizations can claim at least $10,000 in Claude Ship credits, to use within 30 days of claiming. Claim by January 15, 2027. Terms apply.

Figure · [Claude Ship helps teams review PRs, fix them, and decides what's ready to merge.](https://berreta.franleplant.com/024/introducing-claude-ship/#figure-figure-1)

Figure · [Example of Code Review posting findings on a pull request.](https://berreta.franleplant.com/024/introducing-claude-ship/#figure-figure-2)

Figure · [Example of PR Steward working on fixes on a pull request.](https://berreta.franleplant.com/024/introducing-claude-ship/#figure-figure-3)

## Original sources

- [Introducing Claude Ship](https://claude.com/resources/articles/introducing-claude-ship) · 2026-11-23
