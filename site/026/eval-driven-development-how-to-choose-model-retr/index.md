# Eval-driven development: how to choose model, retrieval, and design by testing instead of guessing

Berreta Futura · 2026-11-30 · ARTICLE · Sergii Makarevych

[Article](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Why one check is not enough](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/#section-why-one-check-is-not-enough)
- [Building a test set that stays honest](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/#section-building-a-test-set-that-stays-honest)
- [Who checks what](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/#section-who-checks-what)
- [Result or steps](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/#section-result-or-steps)
- [Reading noisy scores](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/#section-reading-noisy-scores)
- [Choosing the system](https://berreta.franleplant.com/026/eval-driven-development-how-to-choose-model-retr/#section-choosing-the-system)

Eval-driven development means writing the evals before you build the agent. An eval is a scored test of behavior. A golden pairs an input with what must happen, what must not happen, and what good looks like. Once these exist, model choice, retrieval tuning, and architecture stop being debate and become testing. Agents vary across runs, so a single pass can mislead. Score rates across repeats, check with code where a rule can decide and with a model judge only where reading is needed, keep every trace, and ship only on repeat wins. Skip it only for fixed logic with fixed outputs, where unit tests already hold.

## Why one check is not enough

Normal software is deterministic: same input, same output. Agents are not, for two reasons. The model samples from likely next words; a low temperature reduces this variation without removing it, and very low settings can make answers stiff. And many different answers can all be correct, so exact-match checking punishes correct variety.

There is a third problem: the agent chooses its own steps. Give it a search tool and a ticket tool, tell it the VPN will not connect, and three runs may take three paths. Which is correct depends on your rule. One try shows one path. The agent has many.

So ask how often it passes. A trial is one run of one case; pass rate is passes out of trials. Three passes out of five is 60 percent, which means shaky. Start with three trials for everyday cases, but a fault that shows once in ten runs will often hide in three, so three is a first filter, not proof. If trials disagree, the case is unstable: run it more and keep it as a key case. Give critical cases more repeats from the start. More repeats lower the chance of missing a rare fault but never bring it to zero.

## Building a test set that stays honest

No count makes a set good. Method does.

Seed from real failures: past tickets and chat logs with private details stripped, bad live runs, bugs from manual checks. Early logs are thin, so the first set will still have gaps. For each job, test what must happen, what must not happen, and what must keep working. An agent that gains a ticket tool must open tickets for real faults, must not open them for how-to questions, and must still search docs as before.

Add every bug that reaches users as a lasting case. Review at times, merge near copies, keep the odd wording that caused the break. Judge enough by falling surprise: if each release still brings a new kind of mistake, the set is too thin.

Hold back a hidden set you never tune on. If tuning scores are high and hidden scores low, you overfitted. Refresh the hidden set from fresh traffic, and do not fix single hidden cases by hand. Generated cases are a scaffold: they tend to be cleaner than real ones and carry the maker's guess about the right answer, so review them by hand.

## Who checks what

A program first, a model judge second, people third.

Code checks whether the right tool was called, with the right arguments, whether the side effect is real (if the agent says a ticket exists, confirm the record), and whether a citation marker is present. If 42 out of 50 answers include a citation, grounding is weak. Code cannot tell whether wording is kind, clear, or safe.

A model judge reads for tone, policy nuance, and clarity. It is noisy, biased, and costly, so keep it narrow, and prefer a focused grounding check over asking whether something is true in the world. Counter position bias by judging both orders, verbosity bias with a short good example beside a long bad one, and self-preference by judging with a different model family. Have the judge write its reason before the score, with an escape option such as "not enough evidence." Test it on known-bad cases: catching 10 out of 11 is sensitive enough, and the miss shows which example to add. One team found a small judge missed 4 to 5 known-bad cases that a larger model from a different family caught; treat this as their result.

People define good with examples and audit the judge, scoring 30 to 50 replies blind. Agreement on 41 out of 50 means 9 rubric gaps. Then the judge runs alone until the task changes, agreement drops, or a new failure type appears.

## Result or steps

When any path works, gate on the end state: correctness, coverage, sourcing, real side effects. Forcing exact steps blocks valid new solutions, makes tests brittle, and punishes improvement.

When order is the requirement, check the steps: eligibility before action, confirmation before anything irreversible, safety review before the user sees a reply. If 43 out of 50 runs ask for confirmation in the right place, about one in seven acts too early, a blocker for high-stakes actions. A release gate requiring 50 out of 50 confirmation checks on irreversible actions sets the bar at perfection there. Cost belongs here too: a correct answer that called an expensive tool 40 times instead of 3 still fails in production. Promote a step to a gate only with a named rule behind it.

## Reading noisy scores

Run the same agent twice and you may get 82, then 79. Sampling, small sets, and judge variation all cause this. With 20 cases, each case is worth 5 points. Teams start with 20 to 50 real cases to catch big breakage, but never declare a 2-point victory on a set that small.

Compare versions on the same cases and read the flips. Old passes 47 out of 60, new passes 50: if 5 cases were fixed and 2 broke, that is a trade-off, not a clear win. A team added a ticket tool to a docs agent and the average rose, but one how-to case flipped to filing a ticket because the tool description said to use it for VPN issues. The fix was one sentence, narrowing it to requests where IT must act.

Block release only when the candidate is clearly worse than a pinned baseline twice in a row, for example 4 or more net cases on a 60-case set. Tag must-pass cases and block when any flips from pass to fail. Track pass rate, cost, and latency as lines across releases: 47 to 50 out of 60 sounds good until cost doubles and latency rises from 2 seconds to almost 5.

## Choosing the system

Run option A and option B on the same cases with the same judge.

For simple tasks, a small model often lands within 2 to 3 points of a big one, 91 versus 93 out of 100, at about one tenth the cost and twice the speed. Small wins. For multi-step tool use, the big model may fix the same 5 to 10 hard cases small always fails; then the upgrade is proven. Mixed workloads can split by job. The judge usually needs to be stronger than the agent it grades.

For retrieval, check with code whether the right document was retrieved and with a judge whether the answer stayed true to it. Change one knob at a time. A re-ranker that moves faithfulness from 36 to 43 out of 50 for 15 percent extra cost is usually a yes; one point for double latency is a no.

Do not start with multiple agents. Each one adds handoff points, latency, cost, and debugging pain; split only when evals show a pattern separation would fix. Treat cost and latency as first-class scores and set budgets as gates.

## Original sources

- [Eval-driven development: how to choose model, retrieval, and design by testing instead of guessing](https://x.com/sermakarevich/article/2123078038598365335) · 2026-11-18
