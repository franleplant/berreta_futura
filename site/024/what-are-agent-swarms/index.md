# What Are Agent Swarms?

Berreta Futura · 2026-11-30 · ARTICLE · Philipp Schmid

[Article](https://berreta.franleplant.com/024/what-are-agent-swarms/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [The 4 parts](https://berreta.franleplant.com/024/what-are-agent-swarms/#section-the-4-parts)
- [How it runs](https://berreta.franleplant.com/024/what-are-agent-swarms/#section-how-it-runs)
- [When it pays off](https://berreta.franleplant.com/024/what-are-agent-swarms/#section-when-it-pays-off)
- [Trying it](https://berreta.franleplant.com/024/what-are-agent-swarms/#section-trying-it)
- [What comes next](https://berreta.franleplant.com/024/what-are-agent-swarms/#section-what-comes-next)

Until recently, most multi-agent setups used 1 orchestrator handing fixed subtasks to sub-agents that ran in silos and only reported back when done. Swarms work much closer to how humans collaborate on a team: peers take different slices of a problem at the same time, share leads in a common channel, and challenge each other's work before anything is finalized. They pay off when a task is too big for 1 context window or too slow to run step by step. The cost is tokens.

## The 4 parts

A swarm runs several agents at once toward 1 goal. Most working swarms share 4 parts:

- **Coordinator or task queue:** Splits the goal into slices that won't collide and posts briefs stating what each worker owns and what done looks like.
- **Isolated workers:** Each gets a fresh context window and its own sandbox or worktree, so noisy searches stay out of peer contexts and parallel edits can't overwrite each other.
- **Shared message board:** Workers post updates and ping peers with **@mentions**. Idle agents sleep on the board for 0 tokens and wake only when mentioned.
- **Independent verifier:** Checks outputs against the goal, verifies sources or runs tests, and posts fix requests back to the owning worker.

Not every swarm uses all 4. Some drop the coordinator and verifier, letting roles emerge naturally.

## How it runs

Each agent keeps its normal sandbox tools and gets 3 more: **board_read**, **board_post**, and **board_park**. A researcher finds that retries must send a certain header and posts it; the builder reads the board mid-task and adjusts before finishing; the verifier runs the suite and posts a failed test back to the builder. Peers trade leads mid-task instead of waiting for a handoff.

Some setups check every milestone; others let workers explore freely. Because the board is append-only, every decision stays visible in 1 log.

## When it pays off

- **Deep research and due diligence**, with a verifier fact-checking every source.
- **Multi-package refactors**, 1 worker per module.
- **Parallel bug hunts**, where the first agent to find the root cause posts it and the rest switch to verifying and fixing.
- **Independent quality review** before a human sees the result.
- **Model routing by role:** a strong reasoning model for coordination and verification, faster models for routine work.

The tradeoff is token spend. Swarm scaling analysis shows that 4 agents finish roughly twice as fast as 1, but cost about 2x the total tokens. If a task lives in 1 file and takes 2 minutes, a single agent finishes cheaper and cleaner.

## Trying it

In Google Antigravity, Gemini 4 Neon's native `/swarm` command turns your conversation into the coordinator: it splits your goal, spawns isolated workers, and adds a **@verifier**. Open the Swarm UI in the App, or run `/swarm board` in the CLI, to watch the live board and steer workers mid-run.

## What comes next

Current models aren't trained for swarm collaboration, so almost all of it today is harness engineering: collaboration prompts, isolated sandboxes, and scheduled sync points. Early research shows agents can be post-trained to know when to work solo and when to share leads, solving over 25x more coordination tasks at 2x team size. Hugging Face replicated this on 4 Qwen3-0.6B agents for about $50, lifting accuracy from 6.6% to 82.3% while cutting tokens 37.4%.

Once models learn collaboration natively, they will eat these primitives into something simple again.

Figure · [Left, an orchestrator hands tasks to isolated workers; right, a swarm's agents share a message board under a coordinator.](https://berreta.franleplant.com/024/what-are-agent-swarms/#figure-figure-1)

## Original sources

- [What Are Agent Swarms?](https://x.com/_philschmid/article/2127436989637251123) · 2026-11-30
