# Your Ambition is your Agent’s Bottleneck.

Berreta Futura · 2026-12-06 · ARTICLE · Addy Osmani

[Article](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

- [The motor in the old building](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-the-motor-in-the-old-building)
- [Two estimates](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-two-estimates)
- [Slop scales too](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-slop-scales-too)
- [The ladder](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-the-ladder)
- [Divide by 30](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-divide-by-30)
- [Build what you don’t know](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-build-what-you-don-t-know)
- [What stops you](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-what-stops-you)
- [Keep an impossible list](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-keep-an-impossible-list)
- [Move the machines](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#section-move-the-machines)

The 10x to 100x version of your goals may be more achievable with today's models than you think. You need to get past two estimates: yours and the model's, which learned its modesty from us. If you do, you'll rarely be blocked by the agent's ability to do the work. You'll be blocked by the need to verify it, decide about it, or kill it. 10x production is easy these days; 10x validated production is the goal now. Only add zeros as fast as your checks can keep up.

## The motor in the old building

Starting around 1900, US factories swapped steam engines for electric motors but kept the old layout of shafts and belts. Productivity didn't change much. Factories weren't widely built around the motor until the 1920s. Paul David used this in 1990 to explain why computers weren't showing up in productivity statistics. His explanation is partly economic: it often didn't pay to replace a plant that still worked.

Trying a new design now costs far less than rebuilding a factory. Still, every week I see teams keep the same plan with agents: same three features, 30 days instead of 90, and an intern's task for the agent. Astro Teller has said for years that a 10x improvement is often easier than a 10% one, because 10% stays inside the same framework. Be more ambitious than feels reasonable.

## Two estimates

Your agent is only "good for small stuff" because that's all you've asked it to do. The job you give it is the ceiling on what you can discover about its ability. Pretend it's a superintelligence, whether you believe that or not, and run that version of the task; more often than not it can surprise you.

Models learned from humans how long things take, and they inherited our modesty about scope. Sometimes that's intelligent; often it's reflex. Push them further than even they suggest. Give the agent the bigger goal, guardrails and a clear definition of done. Don't script the steps.

## Slop scales too

Whatever lowers the cost of getting things right also lowers the cost of getting them wrong, and by more, when nobody validates anything. There is plenty of evidence that slop is now 1000x cheaper to build than it was two years ago. The printing press made books cheap, and confident gibberish too; it took centuries more to build editors, trustworthy publishers and peer review. The bottleneck moved from production to validation.

Many "AI just produces slop" complaints come from orgs with no spec for what "good" is, so the model guesses. If an agent wrote fifty reasonable-looking features, how many could you ship this Friday and stand behind? Not fifty. That's your real velocity.

## The ladder

Ask: if this were 2x, 5x, 10x or 100x cheaper to make, what would I do? Each multiplier breaks at a different point, and what you must change shows where the bottleneck is. At 2x and 5x you have a faster pair of hands. At 10x the plan changes. At 100x the company changes.

Most people I talk to are at 2x but think they're at 10x. 2x is real, but a team that mistakes it for 10x won't build the verification 10x needs, and will conclude that AI produces slop. You can skip rungs, but you can't skip the checks. Every zero is a new bottleneck to go hunt.

## Divide by 30

Estimates are recollections of how long it took humans to type. When implementation gets cheaper, they don't update; they get discounted. Divide an estimate by 30 and ask what it would take to hit that date.

Take SSO for enterprise customers, scoped for a quarter. An agent can have a working integration with a test IdP in a day. The real constraints are security review and coordination with customers' IT admins; start those today. The assumed constraint is a two-round design doc process meant for a feature you couldn't prototype. The missing verification is automated tests against real IdP sandboxes. It might take two weeks instead of three days, but it definitely isn't a quarter.

Treat this as an experiment, not a commitment; try the "tomorrow" version under the radar. At minimum it shows you where the three weeks went. Speed matters because it gets you evidence sooner, so you can decide sooner what to keep and what to kill.

## Build what you don't know

A public API, a mobile app, a Slack integration: these sit in planning docs for years, because discovery used to cost nearly as much as commitment, so we argued by analogy. Now you can build a decent guess, flag it, show it to the users who asked, and know a week later.

But cheap to build isn't cheap to maintain. Every feature adds support tickets, docs, edge cases and security exposure. Code is cheap. Promises aren't. So separate building to learn from building to maintain:

- Document and date the keep metric before launch.
- Set a kill date; killing is the default.
- Limit the blast radius with flags, cohorts and an "experimental" label.
- Celebrate the kill. If killing hurts careers, nobody really runs an experiment.

## What stops you

As building gets cheaper, the constraint moves to verifying, deciding and killing. Agents can help with all three, but people own the judgment. Lean manufacturing calls done-but-unshipped work inventory, and many teams are about to find out they're running a warehouse. Scarcity used to make our decisions for us. Now discipline has to come from humans with judgment and the guts to use it. The stuff you choose not to build is the product.

Track one signal per constraint: revert rate for verifying, time from evidence to decision for deciding, and the share of missed-threshold experiments killed on time for killing. Watch revert rate first. If it climbs as you add a zero, go back a level and build the checks you skipped.

## Keep an impossible list

Keep an IMPOSSIBLE.md in your repo: each task the agent failed, with the prompt, the context and the check that failed. Models change every few months, and whoever says confidently that an agent can't do X will likely be wrong in three. Many impossible things are simply underspecified. Rerun the list with better inputs and better checks, and let your ambition rise with the results.

## Move the machines

Pick a project you've put off because it seems too big. Divide the estimate by about 30 and write down everything in the way. Some of it is there only because building used to be slow; try without it. The rest are checks you don't have yet; build those first. Then give the agent the goal, guardrails, a definition of done and a way to check its work.

If it works, try something bigger. If it doesn't, find out why: a vague goal, missing checks, or a model that can't do it yet. Fix what you can and add the rest to IMPOSSIBLE.md.

Your plan was probably made when building was expensive. Before you ask an agent to do it faster, ask whether you'd still make the same plan today. If you wouldn't, start there.

I'm writing from an AI lab, and most folks have a token budget. I'm not suggesting you burn through it. Pick the one ambitious task that would teach you most about what your agent can do.

Figure · [Around 1900 factories replaced the steam engine with an electric motor but kept the line shaft, belts and floors, so the machines ran as before.](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#figure-figure-1)

Figure · [The multiplier ladder: at 2x your tools change, at 5x your process, at 10x your verification and at 100x your decisions, with the bottleneck moving from typing to reviewing, coordinating, checking, and finally judgment and taste.](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#figure-figure-2)

Figure · [Dividing an estimate by 30 sorts what stands in the way into three piles: real constraints to start today, inherited constraints to question, and verification constraints to invest in.](https://berreta.franleplant.com/027/your-ambition-is-your-agent-s-bottleneck/#figure-figure-3)

## Original sources

- [Your Ambition is your Agent's Bottleneck.](https://x.com/addyosmani/article/2128026328871952420) · 2026-12-02
