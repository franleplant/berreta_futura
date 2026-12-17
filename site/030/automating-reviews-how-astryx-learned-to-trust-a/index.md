# Automating reviews: how Astryx learned to trust agent PRs

Berreta Futura · 2026-12-14 · ARTICLE · Cindy

[Article](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

- [Why review stalled](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#section-why-review-stalled)
- [Two reviewers that failed](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#section-two-reviewers-that-failed)
- [The model that made sense](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#section-the-model-that-made-sense)
- [Specs](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#section-specs)
- [Results](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#section-results)
- [The new bottleneck](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#section-the-new-bottleneck)

Agents made building Astryx much faster, and review became the bottleneck: about 111 PRs every 2 days, each needing a median of 3 review rounds. Two AI reviewers failed: one learned from watching me, the other followed a checklist. What worked was writing specs and letting the reviewer enforce them. It accepts PRs that meet a spec, rejects those that don't, and sends the rest to a human when no spec covers them. Merged PRs per week went from about 121 to about 454. Specs, not code, are now our source of truth, and they are now the bottleneck.

## Why review stalled

Code moves through four stages: ideate, build, review and land. Agents sped up the first two. Review didn't move, because review is about trust and context, and the reviewer takes on responsibility for what lands.

Review is also a loop. A PR with changes requested goes back to build, so each round holds every PR that failed the last one, plus all the new code. The slowest 10% take 9 rounds. Now every round comes back almost immediately. For human reviewers, it was completely untenable.

## Two reviewers that failed

In July I spent a weekend reviewing 89 PRs with my agent, which recorded my decisions as rules. The rules passed 100 within a week, 142 at their peak. A reviewer applied them, and a critic rejected reviews that didn't meet content standards.

The results were mixed. The agent approved PRs I would have stopped, and requested changes too aggressively on PRs that only needed a rebase and a CI update. With long contexts, its output drifted into its own language. The rule list grew until it contradicted itself. Watching a human didn't give the agent judgement.

Next came a checklist across internationalization, accessibility, API patterns, code quality and design patterns. It was great for components: we now run nightly audits with it, and 41 of 159 graded components improved after their first audit. But it didn't scale for review. Almost every component had its own detail, and new patterns weren't on the list. Worst of all, the reviewer casually accepted new props and APIs. It commented on whether the code was correct, not whether it should be there at all.

## The model that made sense

Agents are getting better at finding defects, but they're still quite bad at judgement: whether to accept a new prop or API, how to scope a change correctly. So don't ask the agent to make the judgement call. Make it once, write it down precisely, and let the agent enforce it. The more precisely you define the space, the better your agents can guard it for you.

## Specs

We started on Aug 30, 2026. Each spec has structured front matter linking it to related specs and evidence, and a lookup script lets agents find the right one fast. Our contribution skills point agents to the specs, so they write code to spec.

The reviewer sorts PRs into three buckets: accept, reject, or needs human. In the week of Nov 30, across 2,402 AI reviews on the 407 PRs it approved at least once, 30% approved, 55% requested changes and 14% went to a person. That last bucket matters most: it's how we keep human oversight on the system and keep our contracts clean.

## Results

We have 372 specs, 323 of them approved. Merged PRs per week rose from about 121 before AI review to about 454. Median time from open to merge went from 31–43 hours with AI review but no specs to 3.3–5.5 hours today. That's close to the 1–8.5 hours we had when nearly every PR came from the core team, at almost four times the merged volume.

Specs also let us rebuild Astryx for iOS. Our Swift native package has 106 merged PRs, built against just 17 specs.

Engineers now land once they pass automated review. New specs still get a human review. We found that human review can trip up the loop: the bot picks up changes immediately, but a human review lingers until the reviewer remembers to clear it.

## The new bottleneck

Specs are now the bottleneck. Defect fixes pass easily, but any new feature or component triggers "needs human," and a steward has to write a spec. I don't think I'd ever be comfortable having an agent make those decisions, then again who knows. A year ago, I didn't think I'd ever allow agent reviews at all.

What we learned:

- **Write specs for agents.** Have an agent write explainers for humans. When we back-tested, making specs more human-readable made review worse.
- **Govern with modules.** Give each shared system, such as overlay stacking or focus, its own module spec, and have component specs point to it.
- **Keep a "needs human" path.** Anything new goes to a person, who decides and writes the spec.
- **Record behavior and intent.** A decision log grows and contradicts itself, and implementation details lock in one way of building something.

We once thought code was the source of truth and that review always needed a human. Now specifications are our source of truth, and we accept and merge far more code.

Figure · [Code flows through four stages: ideate, build, review and land.](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#figure-figure-1)

Figure · [Review is a loop: build, review, then changes requested send the PR back to build.](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#figure-figure-2)

Figure · [Attempt 1: I review PRs with my agent, it records my decisions as rules, a reviewer bot applies them, and a critic checks each review.](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/#figure-figure-3)

## Original sources

- [Automating reviews: how Astryx learned to trust agent PRs](https://astryx.atmeta.com/blog/automating-reviews) · 2026-12-10
