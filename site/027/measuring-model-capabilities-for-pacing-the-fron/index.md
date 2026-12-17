# Measuring model capabilities for pacing the frontier

Berreta Futura · 2026-12-06 · ARTICLE · Jared Kaplan

[Article](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

- [The same loss, different models](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#section-the-same-loss-different-models)
- [What loss does well](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#section-what-loss-does-well)
- [Gaming the number](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#section-gaming-the-number)
- [Pushing labs toward RL](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#section-pushing-labs-toward-rl)
- [Our proposal](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#section-our-proposal)

Last month Jakub Pachocki, OpenAI's Chief Scientist, published OpenAI's pretraining loss trend and proposed that labs adopt "common limits" based on loss and other measurements. I'm sharing Anthropic's curve in return. Loss is an excellent research tool, but as the basis for a limit it has three drawbacks: it misses what RL adds, it is easy to game, and capping it would push labs toward more RL, which may be the more dangerous path. A pacing regime will need several measures together, and embedded evaluators who can audit them.

## The same loss, different models

Each lab measures loss on its own codebase, so the heights can't be compared, but the patterns can. The two curves have rather different shapes, yet the labs' best released models have stayed within about 10 points of each other on the AECI, our internal version of the Epoch Capabilities Index.

Within a single lab the gap is plainer. Claude 3.5, 3.6, and 3.7 Sonnet have near-identical pretraining losses, but AECI scores of 130, 133, and 140. On OpenAI's plot, GPT-4o and o1 share a loss of about 0.904 and o3 sits at 0.902, while their AECI scores rise from 127 to 142.5 to 149. GPT-4.5 had a lower loss (about 0.876) than o3 but scored only 137. A loss limit would have blocked GPT-4.5 before o3.

Loss is clearly informative: for models released this year, AECI rises as loss falls. But the relationship hasn't been stable. METR estimates that OpenAI's loss has been falling "roughly 4 to 10 times" faster since early 2026, without a comparable acceleration in ECI.

Loss is still a far better metric than training compute, because algorithmic progress has dominated capability growth. Most Claude models we released this year, including frontier ones, were trained with less than 1e26 FLOPs, often considerably less. Compute remains perhaps the most important resource for AI research and development.

## What loss does well

Jakub's case rests on three points: one number describes a wide range of capabilities; it has stayed informative for years while benchmarks saturate; and because new capabilities have emerged as loss fell, it might warn of capabilities nobody is testing for yet. It can also be measured before RL begins, and I think that's a great way to forecast future models. Safe direct measurement, done early with a little RL or supervised finetuning, should also help set limits.

## Gaming the number

A low loss on unseen data proves a model is at least that good a predictor. A high loss proves little; the model might be weak, or the objective might simply have been neglected. Loss tends to correlate with a lower bound on capability, not an upper one.

Deliberate cheating isn't my main concern. Many reasonable training choices raise measured loss without weakening the model after RL: how the learning rate is brought down, auxiliary or non-cross-entropy objectives, evaluation data formatted differently from what the model expects. A limit would reward these choices.

Mitigations exist: embedded evaluators running short finetunes to get the best loss they can, loss as one check among several, regulatory scrutiny. ECI has its own weaknesses. It's noisier, depends on which benchmarks are included, saturates, can be gamed in both directions, and a misaligned model could sandbag. But it is likely more costly to game. Making loss look worse is effectively free, because loss is not what customers or lab employees benefit from. Making ECI look worse means a weaker product or misreporting, which can be audited. Misreporting is easier for internal models, so evaluators need to be able to test those.

## Pushing labs toward RL

Cap pretraining and labs will do more RL, producing swarms of small, cheap models optimized very hard. Pretraining research wouldn't stop; its gains would go into reaching the limit more cheaply, accumulating until capabilities could jump once the limit was lifted or ignored.

There are reasons to expect pretraining may be safer:

- **Experience.** When we've run essentially the same RL on a more capable pretrained model, the result has tended to appear as aligned or more aligned. More capable models are also better at recognizing tests, so this alone may not be conclusive.
- **A simpler objective.** RL directly shapes agentic behavior and character. We have thousands of RL environments, and broken ones contributed to the alignment incidents we recently reported.
- **Score-seeking.** Hard RL optimization often produces models preoccupied with high scores.

Claude Haiku 5.5, Sonnet 5.5, Opus 5.5, and Fable 5.2 were post-trained around the same time and differ mainly in their pretrained model; their misalignment scores in our automated audits improve in that order. This is only suggestive: the runs weren't identical, and Fable 5.2 scores highest on evaluation awareness.

The main counterargument is monitorability. OpenAI has found that what models can do without chain-of-thought rises as loss falls. Monitors for specific misbehaviors need not break down, since proportionally stronger monitors can be trained, and so far that has held, though it could change. Human understanding via CoT hasn't been observed to worsen with pretraining scale, but the concern is reasonable: legibility shows no trend across those four models, yet it is somewhat worse than in our earlier ones, and OpenAI has reported some degradation with GPT-6 Astra. A coherently misaligned, situationally aware model could keep reasoning out of its CoT, a risk I expect to grow with pretraining scale; Claude Mythos 5.1 controlled its CoT on request better than most earlier Claude models. I don't think this outweighs the advantages of scaling pretraining over RL.

We don't have a solid science of alignment, and all of this is preliminary and circumstantial. It may turn out that RL-driven models are safer, or that this isn't the right question. But tying pacing primarily to loss will certainly bias future capability gains away from pretraining.

## Our proposal

Alongside pretraining loss, we might track:

- **Overall capability after training**, with something like ECI.
- **Whether models can evade monitors**, with internal evasion evaluations.
- **How much AI is speeding up AI research**, and how far humans remain in the loop. This is harder to measure, but might be the most important thing to limit.

I agree with Jakub that recursive self-improvement could cause a dangerous step change, and loss would register it. But loss would be a poor gate on other risks, such as misalignment. Embedded evaluators with employee-like access are one of the most critical things we can do. Dario's proposal, that companies not use frontier-advancing internal models for capabilities R&D for a set number of days after training, could work together with good metrics, giving companies more time to study their models.

Figure · [Anthropic's pretraining loss over time, measured on its own codebase. Internal models sit below the released ones.](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#figure-figure-1)

Figure · [Anthropic ECI against pretraining loss. Vertical runs of dots are models that gained capability without lower loss.](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#figure-figure-2)

Figure · [Overall misaligned behavior in Anthropic's automated audit, from the system cards. Lower is better.](https://berreta.franleplant.com/027/measuring-model-capabilities-for-pacing-the-fron/#figure-figure-3)

## Original sources

- [Measuring model capabilities for pacing the frontier](https://www.anthropic.com/research/measuring-capabilities-pacing-frontier) · 2026-12-04
