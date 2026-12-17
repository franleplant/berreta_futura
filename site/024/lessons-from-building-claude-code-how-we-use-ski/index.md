# How we use skills in Claude Code

Berreta Futura · 2026-11-30 · ARTICLE · Thariq Shihipar

[Article](https://berreta.franleplant.com/024/lessons-from-building-claude-code-how-we-use-ski/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [The nine kinds](https://berreta.franleplant.com/024/lessons-from-building-claude-code-how-we-use-ski/#section-the-nine-kinds)
- [Writing them](https://berreta.franleplant.com/024/lessons-from-building-claude-code-how-we-use-ski/#section-writing-them)
- [Sharing and measuring](https://berreta.franleplant.com/024/lessons-from-building-claude-code-how-we-use-ski/#section-sharing-and-measuring)

Skills are among the most used extension points in Claude Code, and at Anthropic we have hundreds in active use. A skill is a folder, not a markdown file: it can hold scripts, assets and data the agent discovers and uses. When we cataloged ours, they clustered into nine categories, and the best fit cleanly into one. Verification skills have had the most measurable impact on Claude's output quality internally. The highest-signal content in any skill is its Gotchas section. Most of our best skills began as a few lines and a single gotcha, then got better as people kept adding to them.

## The nine kinds

This isn't a definitive list, but it's a useful way to find gaps. Skills that straddle several kinds confuse the agent.

- **Library and API reference:** how to use a library, CLI or SDK correctly, often with snippets and a list of gotchas.
- **Product verification:** how to test that code works, often paired with Playwright or tmux. It can be worth having an engineer spend a week making these excellent. Consider having Claude record a video of what it tested, or enforcing programmatic assertions on state at each step.
- **Data fetching and analysis:** connections to data and monitoring stacks, with credentials, dashboard IDs and common workflows.
- **Business process and team automation:** repetitive workflows in one command. Saving previous results in log files can help the model stay consistent.
- **Scaffolding and templates:** framework boilerplate, especially where requirements are in natural language and code can't cover them.
- **Code quality and review:** may run automatically in hooks or a GitHub Action.
- **CI/CD and deployment:** fetching, pushing and deploying code.
- **Runbooks:** take a symptom, walk a multi-tool investigation, produce a structured report.
- **Infrastructure operations:** routine maintenance, some of it destructive, where guardrails help.

## Writing them

**Don't state the obvious.** Claude already knows how to code and can read your codebase. Give it what pushes it out of its normal way of thinking. Our frontend design skill came from iterating with customers to steer Claude away from patterns like the Inter font and purple gradients.

**Build a gotchas section** from the places Claude fails, and keep adding to it. For example: "The `subscriptions` table is append-only. The row you want is the one with the highest version, not the most recent `created_at`."

**Use the file system for progressive disclosure.** Tell Claude which files the skill contains, such as `references/api.md` or a template in `assets/`, and it will read them when needed.

**Avoid railroading.** State the goal and constraints, not every step: "Cherry-pick the commit onto a clean branch. Resolve conflicts preserving intent. If it can't land cleanly, explain why."

**Think through setup.** Store user context in a `config.json`; if it's missing, the agent asks. Use the AskUserQuestion tool for multiple choice.

**Write descriptions for the model.** At session start, Claude scans every skill's description to decide whether one fits the request. The description says when to trigger: "Monitors a PR until it merges. Trigger on 'babysit', 'watch CI', 'make sure this lands'."

**Help Claude remember.** An append-only log, JSON files or a SQLite database let a skill read its own history. `${CLAUDE_PLUGIN_DATA}` gives a stable directory for this.

**Store scripts.** Code lets Claude spend its turns on composition instead of rebuilding boilerplate. Give it helpers with gotchas in their docstrings, and it will compose them into one-off scripts for questions like "What happened on Tuesday?"

**Use on-demand hooks.** These activate only when the skill is called and last for the session. `/careful` blocks `rm -rf`, `DROP TABLE`, force-push and `kubectl delete`; you only want it when you know you're touching prod. `/freeze` blocks edits outside a chosen directory.

## Sharing and measuring

Check skills into `./.claude/skills`, or publish them as plugins in a marketplace. Checking them in works for small teams across few repos, but every checked-in skill adds a little to the model's context. At scale, a marketplace lets people choose what to install.

No central team decides what goes in. Authors post skills to a sandbox folder in GitHub and point people to them in Slack; once a skill has traction, which its owner decides, they open a PR to move it into the marketplace.

Dependencies between skills aren't built in yet. Reference another skill by name and the model will invoke it if it's installed.

We log skill usage with a PreToolUse hook, which shows us which skills are popular and which are undertriggering.

Best practices are still evolving.

Figure · [A three-by-three grid of skill categories with example skill names: Library and API Reference, Product Verification, Data and Analysis, Business Automation, Scaffolding and Templates, Code Quality and Review, CI/CD and Deployment, Incident Runbooks, Infrastructure Ops.](https://berreta.franleplant.com/024/lessons-from-building-claude-code-how-we-use-ski/#figure-figure-1)

Figure · [A queue-debugging skill folder where SKILL.md is the hub and stuck-jobs.md, dead-letters.md, retry-storms.md and consumer-lag.md are spokes.](https://berreta.franleplant.com/024/lessons-from-building-claude-code-how-we-use-ski/#figure-figure-3)

## Original sources

- [Lessons from building Claude Code: How we use skills](https://claude.dev/blog/lessons-from-building-claude-code-how-we-use-skills/) · 2026-06-03
