# Why I Like Working on Hard Problems

Berreta Futura · 2026-11-30 · ARTICLE · Riccardo Busetti

[Article](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [What makes a problem hard](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-what-makes-a-problem-hard)
- [You learn more along the way](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-you-learn-more-along-the-way)
- [You work with exceptional people](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-you-work-with-exceptional-people)
- [You learn how to reason effectively](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-you-learn-how-to-reason-effectively)
- [You get used to being stuck](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-you-get-used-to-being-stuck)
- [You develop a taste for what is worth solving](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-you-develop-a-taste-for-what-is-worth-solving)
- [You get a lot of satisfaction](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-you-get-a-lot-of-satisfaction)
- [You make other work possible](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-you-make-other-work-possible)
- [Do it for the love of the game](https://berreta.franleplant.com/026/why-i-like-working-on-hard-problems/#section-do-it-for-the-love-of-the-game)

I've always been drawn to problems that were hard *for me*: problems where getting from what I know to a solution I can trust requires a step I don't yet know how to take. They can be stressful, but there's a lot to like. You learn more, you tend to meet ambitious, curious people, you reason better, you get used to being stuck, and you develop a taste for what is worth solving. The satisfaction is addictive, provided you are passionate about the work, and solving a hard problem can make other work possible. I left a talk by Steve Wozniak thinking that **loving the work is the only way to keep solving problems this hard**.

## What makes a problem hard

The missing step might be finding an explanation, deciding what to give up, or figuring out whether your solution actually works. You might see symptoms without knowing which share a cause. Constraints can pull in different directions. Experimentation can be slow, and several explanations may fit the same evidence.

## You learn more along the way

The value isn't just in the solution. It's also in finding it: getting stuck, simplifying, breaking the problem into parts, sometimes developing new techniques just to make it solvable. The tools built to reach a discovery can be as impactful as the discovery itself, if not more so. Calculus was developed to solve particular problems; derivatives and integrals went on to transform many fields.

I believe using AI to solve the hardest problems will be one of the most impactful developments in our history. But I worry that AI tends to take a more direct path, skipping the detours we might take ourselves. Those detours can lead to discoveries we weren't looking for.

## You work with exceptional people

Hard problems tend to draw ambitious, curious people. The harder a problem looks, the more motivation it takes just to start. The best engineers I've worked with make the people around them better. Sometimes I learn just by watching how they work through a problem.

## You learn how to reason effectively

You build one line of reasoning on another and track the assumptions each depends on. Most of these problems are too complex to hold in your head, so it helps to break them into parts. While reasoning, you may discover the problem was framed in the wrong way, and reframing it can give a better solution.

I ran into this building a schema change system for [Supabase ETL](https://github.com/supabase/etl). The goal was to make schema changes deterministic and let replication resume safely after a crash, with a design we could use across destinations. After several approaches, I decided to capture the table's schema in the same PostgreSQL transaction that changed it. Writing those snapshots to the write-ahead log (WAL) gave us an ordered history of schema versions. Schema application became a diffing problem: compare what the destination had applied with what it needed next. If we crashed and had to resume from before a change, the same comparison could guide us in applying earlier versions during replay.

It took a lot of trial and error. Changing how we thought about the problem made a big part of it simpler. We kept finding edge cases months after the first release. The solution is still far from perfect, and we're constantly improving it.

## You get used to being stuck

The more often you get stuck, the better you become at getting unstuck. You get a feel for what to try next: question an assumption, run an experiment, break the problem into smaller pieces. The artifacts of that search, whether thoughts, programs, or papers, are extremely important independently of whether the problem is ultimately solved. A manufacturing project may need complicated machines and still be scrapped; those machines could be used for something else.

## You develop a taste for what is worth solving

Working on hard problems is one of the primary ways to develop that taste. Some problems are hard because they need several new ideas. Others are hard because of how the system is designed. A small change can be arduous if it means touching a hundred files.

With practice, you recognize whether a problem is inherently hard or made hard by its context. That distinction is crucial for deciding what merits your time. A problem may be worth solving even if emerging technology or ongoing research is likely to make it easier. Knowing when to wait takes judgment and taste, acquired only by working on these problems.

## You get a lot of satisfaction

It's easy to underestimate how much work a hard problem can take. For many of us, the satisfaction of figuring it out keeps us going, and it's even better when one solution makes the next problem easier. That satisfaction often depends on how a solution is implemented: an elegant proof in mathematics, a design that makes code easier to understand in software, fewer parts in mechanical engineering. I get the most satisfaction when the solution itself feels elegant.

## You make other work possible

Solving a hard problem can let others take on problems they couldn't tackle before, open new fields, and lead to new discoveries. The giants on whose shoulders we stand dedicated their lives to the hardest problems in their disciplines.

## Do it for the love of the game

At Supabase Select, we hosted Steve Wozniak, one of the people who inspired me to become a software engineer. He said he'd done a lot of work for others for very little pay because he enjoyed it. He acknowledged that some took advantage of him, but he continued because he genuinely loved the work.

## Original sources

- [Why I Like Working on Hard Problems](https://riccardobusetti.me/posts/why-i-like-working-on-hard-problems) · 2026-11-29
