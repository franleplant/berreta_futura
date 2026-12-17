# Unhobbling agent harnesses

Berreta Futura · 2026-12-14 · ARTICLE · Lance Martin

[Article](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

- [Patching a gap Claude no longer has](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/#section-patching-a-gap-claude-no-longer-has)
- [Telling Claude how to solve problems](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/#section-telling-claude-how-to-solve-problems)
- [Hiding or distorting resource signals](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/#section-hiding-or-distorting-resource-signals)
- [What to do](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/#section-what-to-do)

Harnesses need to balance adding structure with getting out of Claude's way. As Claude gets more capable, structure that once patched its limits now hobbles it: verification rituals, per-step reviewers, scripted reasoning, fixed workflows, narrow tools, mandatory delegation, boosters, and hidden or undersized budgets. On our toy support-desk benchmark, a verification ritual raised cost per ticket ~23% and a per-step reviewer ~89%, with no gain in accuracy. A tight token budget cut late-shift resolution from 100% to 41%. Our audit commands find these patterns. The right amount of structure changes from model to model.

## Patching a gap Claude no longer has

Claude has gotten better at checking its work and at long tasks. Yesterday's best practices are today's anti-patterns.

- **Verification rituals.** Earlier models called work done without checking it. Starting with Opus 5, Claude checks its own work unasked, and our docs now recommend removing "double-check your work" instructions. Telling Opus 5.5 to look an order up again after any refund or escalation raised cost ~23% without any gain in performance.
- **Redundant review.** For a game maker built with Opus 4.5, we ran an evaluator after each build stage. With Opus 4.6, we moved it to one final check. A reviewer checking every tool call raised cost ~89% and didn't improve accuracy.
- **Reasoning scaffolds.** Since Claude 4, interleaved thinking has made dedicated think tools unnecessary in most cases. With Opus 5.5, asking Claude to write out its reasoning may even cause a request to be declined.

## Telling Claude how to solve problems

- **Fixed process.** For Opus 5 and Fable 5, Claude Code removed over 80% of its system prompt, including many fixed rules, with no measurable loss on coding evaluations. "Avoid comments by default" became "match the surrounding code's comment density, naming, and idiom." For Fermat's Last Theorem, we replaced the Prove2Me platform with git and a SQL database, and an early Fable 5.2 chose how to coordinate the team. Starting from parts of the earlier proof, it finished faster and used one-third of the output tokens. Over 30 hours, 1,000 agents made 36,612 writes and 311,734 reads to tables nobody had told them to build.
- **Narrow tools.** A narrow tool's author decides in advance what it can do. For a capable model, it can become a ceiling. Given a shared database instead of a messaging tool, Claude created tables for announcements, assignments, notes, subtasks, and finished work.
- **Mis-calibrated sub-agents.** Claude now delegates without being told. Across several enterprise deployments, a single agent using skills often outperformed a pre-defined specialist team. Requiring Claude to delegate fact-finding, rather than offering it, raised cost ~55%, and Claude often looked up the same order anyway.

## Hiding or distorting resource signals

- **Undersized budgets.** We gave Claude a 6,000-token countdown for 12 tickets. Nothing enforced it, but Claude stopped and wrote hand-off notes that nothing picked up. It resolved 41% of late-shift tickets, against 100% with 40,000 tokens.
- **No clock.** Without elapsed time against a timeout, Claude may start work it can't finish, or stop when it still has time to check. Opus 5.5 is highly responsive to elapsed time when a harness shows it.
- **Boosters.** IMPORTANT, MUST, and CRITICAL are now a secondary, uncalibrated effort signal. Use the effort parameter instead. "Be extra careful on every ticket" added a refund-history check and raised cost about 11%.

## What to do

- Check finished work against clear completion criteria. Send specific failures back, and limit retries.
- If work looks shallow, try higher effort before adding instructions.
- Give the goal, the reasons, and completion criteria. Prescribe steps only when their order or completeness matters. For rules you keep, say when they apply and why.
- Prefer general tools like shell or SQL. Keep narrow tools that enforce a boundary or that testing shows are useful.
- Say when delegation is worthwhile. Don't mandate it or fix roles.
- Show real time and token limits, and say whether to finish quickly or use what's available. Keep hard limits as backstops, and keep required approvals.
- In unattended runs, give Claude a tool to report problems with its task or environment.

To audit `CLAUDE.md` and skills, run `/doctor prompt-audit`. For custom harnesses, run `/claude-api prompt-audit` and `/claude-api harness-audit`. On eight anti-patterns we planted ourselves, the audits cut cost per ticket about 23% and raised accuracy around 0.8 points. Treat this as illustrative. Run evals before and after, and compare score and cost. This guidance may not apply to every harness, and it changes as Claude gets more capable.

Figure · [A conceptual plot of performance against harness structure.](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/#figure-figure-1)

Figure · [An agent loop in which a double-check line in the prompt adds a repeat order lookup.](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/#figure-figure-2)

Figure · [An agent loop in which a reviewer model checks every tool call before it reaches the tools.](https://berreta.franleplant.com/029/unhobbling-agent-harnesses/#figure-figure-3)

## Original sources

- [Unhobbling agent harnesses](https://claude.dev/blog/unhobbling-agent-harnesses/) · 2026-12-08
