# Building a software factory around human attention

Berreta Futura · 2026-11-30 · ARTICLE · Jason Harding, Jay Agrawal, Alok Dhamanaskar

[Article](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [The bottleneck](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#section-the-bottleneck)
- [What the factory is](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#section-what-the-factory-is)
- [How it eases attention](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#section-how-it-eases-attention)
- [How we run ours](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#section-how-we-run-ours)
- [What we’ve seen so far](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#section-what-we-ve-seen-so-far)
- [What’s still open](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#section-what-s-still-open)
- [Try it](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#section-try-it)

Our agents got faster at writing code than we got at reviewing it. The limit on how much we can hand to agents is human attention, so we built our software factory around where it's spent. Scheduled workers carry items from the task board through Discover, Triage, Design, Implement, Release and Monitor, and Learn refines every step's skills from the corrections people make. A person comes in only where a decision is needed. About 85% of the open items on our board already have a pull request, and nothing reaches our main branch without a person's review. It's early, and we haven't solved this. We're open-sourcing how we run it.

## The bottleneck

Pull requests got bigger and arrived faster, and each one often has to answer every question at once: does it work, is this the right approach, is this even the right problem? The more of the lifecycle we automate, the tighter review gets, and a team either lets reviews pile up or skims them. Review agents and skills get you part of the way, but reviewing well depends on context outside the repo and is hard to keep current.

## What the factory is

A layer on top of an agent harness. Each step of the lifecycle has its own worker, an agent that runs on a schedule on a shared host and picks up items where the previous step left them. Every worker runs a verification loop and leaves verifiable output a person can review before the work moves on, or audit later. Learning is built in: each time Learn runs, it reads every correction on board items and pull requests and proposes changes to the existing skills.

We wrote down how we run it as prompts and skills, which we call the Manual. A team writes an instance, its own configuration and skills connecting the Manual to its repo, board and hosting. An instance can also define a goal that feeds every learning cycle.

## How it eases attention

**It spreads the decisions.** Triage settles what the problem is and who needs to weigh in, so nobody opens a pull request wondering whether to do it at all. Design writes a spec when a change needs one. Implement works through review comments and CI itself, so a reviewer first sees the change when it's ready for a person. The pull request stops being the one place that has to catch everything.

**It makes each review easier.** Every step checks its candidate against the signals the team trusts, from build and tests to review agents and agreed practices. If it misses the bar, it tries again; if it keeps churning, it stops. It settles a choice itself when an ordinary change could undo it, and asks a person only when the choice is hard to undo. For a change, it leaves a page written from the run's own checks: what changed and why, the alternatives weighed, what each check found and what wasn't run. Often a person reads that page rather than every line of code.

**It cuts context switches.** Nobody creates a session, picks a ticket and hands it over. The factory picks up work from the board, and Monitor raises follow-ups that Discover puts beside what people file. Its questions arrive as comments on the board item or pull request. Workers remember nothing between runs, so everything they need lives there too. It favors throughput over latency; when something can't wait, a person can start a worker on that one item.

## How we run ours

Our workers run headless on Kiro CLI, on a schedule in Lambda MicroVMs, with items on our task board and changes through GitHub pull requests and CI. Our skills check each change against our architecture's invariants, follow it through every Kiro client and channel, and read production telemetry.

## What we've seen so far

Less of our time goes to starting agents and checking on them, and more to deciding what's worth building and whether it's right. The factory also follows changes through release and checks whether they helped, which we didn't do for every change before. We watch most closely how often it needs one of us, and whether it was for the right reason.

On safety, the training wheels stay on for our main branch. Our edge build, an internal build with unmerged changes, including implementations built ahead of their design's approval, is where the factory gets room to make mistakes. On our board, 14% of open items wait on a decision the factory flagged, and more than twice as many wait on a review we require before merging. We'd rather earn trust in less review than assume it, so our instance's goal is gathering evidence about which kinds of change could safely go without a reviewer.

On pace, the factory was stopping to ask too often: Implement escalated whenever review rounds stopped converging. Now it settles choices an ordinary change could undo, stating the choice and the alternative at the top of the pull request, and escalates only when a choice is hard to undo, like a change to persisted data, a public interface or security behavior.

## What's still open

Pace is still open. Spreading decisions out means more of them, jumping between unrelated tasks; some days it feels like a homework generator for humans. We still ask an agent to explain what the factory produced before we can decide on it.

Context and memory aren't solved. Most of what a good reviewer knows still lives in people's minds, and on a large existing repo a new factory starts cold. A durable representation of the codebase, built from the code itself, is a direction we're exploring.

Today the factory takes one-off tasks and bugs; larger features are what we want it to take on next. As evidence from the edge build accumulates, we expect to set autonomy per kind of change. If this works, it reaches upstream into product and UX discussions and downstream alongside operations. We don't know yet how far that goes.

## Try it

The Manual is at [kirodotdev-labs/sample-kiro-factory-manual](https://github.com/kirodotdev-labs/sample-kiro-factory-manual). Point your agent at the `factory-setup` skill to write an instance, and give the factory a few backlog items. You'll need Kiro CLI, a GitHub repo and the GitHub CLI. Workers use credits whether or not anyone is watching, so start small, and give the factory its own account with access to that repo only.

Figure · [Diagram of the factory cycle with six boxes joined by arrows in a loop.](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#figure-figure-1)

Figure · [Diagram of the loop every step runs.](https://berreta.franleplant.com/024/building-a-software-factory-around-human-attenti/#figure-figure-2)

## Original sources

- [Building a software factory around human attention](https://kiro.dev/blog/software-factory-human-attention/) · 2026-11-25
