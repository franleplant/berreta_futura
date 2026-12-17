# We Must Pace the Frontier, Part 2

Berreta Futura · 2026-11-30 · ARTICLE · Dario Amodei

[Article](https://berreta.franleplant.com/024/dario-amodei-we-must-pace-the-frontier-part-2/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [Why the “how” matters](https://berreta.franleplant.com/024/dario-amodei-we-must-pace-the-frontier-part-2/#section-why-the-how-matters)
- [Five principles for legislation](https://berreta.franleplant.com/024/dario-amodei-we-must-pace-the-frontier-part-2/#section-five-principles-for-legislation)
- [What Anthropic has done](https://berreta.franleplant.com/024/dario-amodei-we-must-pace-the-frontier-part-2/#section-what-anthropic-has-done)
- [Going forward](https://berreta.franleplant.com/024/dario-amodei-we-must-pace-the-frontier-part-2/#section-going-forward)

The risks of AI depend heavily on the choices made by the people who build it, and the societies that govern it. I think stopping or pausing AI is infeasible and undesirable, but at this most treacherous stretch we need to slow down enough to navigate it safely. I suggest an early outline of frontier AI legislation built on five principles: risk assessment requirements, testing and auditing, embedded evaluators, a speed limit to prevent full recursive self-improvement, and pacing the frontier. Anthropic has begun taking voluntary steps toward each, most of them experiments rather than permanent commitments. Among them, we delayed pretraining of our next model by at least six weeks to improve its security and alignment.

## Why the "how" matters

People ask whether AI's benefits are worth its risks, or picture building it as rolling grim cosmic dice. I believe that is the wrong way to look at it. The size of the risks is something we can change with our actions.

This led to the "Race to the Top": showing by example that responsible practices are possible, and using market-like forces to induce them across the industry. When a candidate joins us because of some practice X, I ask them to tell the companies they turned down. Almost without fail, those companies become more interested in X.

The tension is real. The Race to the Top works better if you lead, but leading also accelerates the field. We've navigated this imperfectly and made many mistakes, but in my view our track record validates the strategy.

Now everything is happening faster, and AI is surpassing human capabilities in domain after domain. We must not let authoritarian states build AI first, the benefits are great, and I believe AI can be built safely; if we ever came to believe otherwise, we would stop. But we need to slow down.

## Five principles for legislation

**Risk assessment.** Requirements should cover internal training and deployment, not only commercial releases, since internal models can cause alignment incidents or be stolen. Companies should publicly disclose serious incidents and share sensitive information with evaluators or regulators.

**Testing and auditing.** Government agencies or licensed third parties should test frontier models for biology, cybersecurity, loss of control, and other national security risks. Government should be able to block releases and internal training or deployment that present unacceptable risk, through a well-defined administrative process. This should include red teaming of how companies protect weights and algorithmic secrets.

**Embedded evaluators.** Frontier companies should grant roughly employee-like access to evaluators who can verify that safety practices work as described. Bank supervision offers a model.

**A speed limit on full RSI.** Recursive self-improvement is a spectrum. AI companies have used models for mundane work on their own systems for years. At the far end, a model builds its successor, which builds its successor, with no human understanding. AI can't do this yet, but may soon, and I believe it would be dangerous for any company to do it. A promising line is a waiting period, perhaps 60 to 90 days at first, during which a significantly more capable frontier model can't be used to enhance future frontier models. It would act as a control rod on the automation loop.

**Pacing the frontier.** Legislation could (a) limit compute for capabilities R&D or (b) block models that reach capability thresholds without matching gains in safety and security. I remain open to both but currently favor (b), because it more directly rewards making models safer. An agency such as CAISSI could set the thresholds.

A few further points:

- These rules should apply only to companies at or near the frontier.
- A federal bill should be a floor, not a ceiling; states should be free to go further in most areas.
- Regulation should not weaken tort liability, and liability alone is not enough.
- To stay ahead of autocracies, pair domestic regulation with strong export controls, blocks on Chinese remote access to datacenters, and strong security against theft and distillation. I urge Congress to pass the MATCH, AI OVERWATCH, and Chip Security acts as part of the NDAA.
- No one should trust self-regulation as a complete solution. One company's defection is enough to put the public at risk, so compliance must be mandated in law, as in aviation and pharmaceuticals.

I don't yet know what is politically feasible, but passing as much of this as possible will be one of my top priorities.

## What Anthropic has done

Most of these steps are experiments, and we are iterating on them.

**Risk assessment.** We recently began risk assessments for internal training and deployment. They go to our board, Long-Term Benefit Trust, and external evaluators, and we will work toward sharing key content publicly. Approval by our Responsible Scaling Officer gates substantially more powerful runs; we aim for independent audit as well.

**Testing.** We paused the general release of new frontier models, pushing back some launches, until our misuse classifiers meet the standard more capable models require. We also delayed full internal deployment of a frontier model while we strengthened monitoring and controls.

**Embedded evaluators.** We have begun granting employee-like access and will add more evaluators.

**Speed limit.** As an experiment, for 14 days after training each frontier-advancing model, we won't use it for research aimed at improving future models' capabilities. That is far shorter than 60 days, but it prevents the tightest version of the loop. We may lengthen it.

**Pacing.** We delayed pretraining of our next model by at least six weeks, from November to January, mainly to improve weight security and alignment. No incident caused this; we did it proactively, and we will extend it if we aren't satisfied by January. Six weeks is substantial when US frontier companies are rarely more than a few months apart. In the meantime:

- We moved dozens of technical staff from RL, pretraining, and inference to alignment, security, monitoring, and safeguards, and are now moving over 100 more, including several senior capabilities leads.
- We set up highly restricted clusters for our most sensitive models, the early stage of a larger weight-security program.
- We found and fixed over 18,000 security issues in our internal systems, which is representative of what AI-driven vulnerability discovery is finding across the industry.
- We are replacing third-party dependencies with internally built software, cleaning RL environments and pretraining data, and assessing new algorithmic advances for alignment and monitorability before using them.

We have not paused smaller-scale internal R&D, which will make up some, but far from all, of the delay.

## Going forward

We will keep refining these steps, add some to our Responsible Scaling Policy, and publish regular updates. We remain committed to a future of abundance and scientific wonders, and believe AI can bring it. To get there, we must build with extraordinary care.

## Original sources

- [Dario Amodei — We Must Pace the Frontier, Part 2](https://darioamodei.com/post/we-must-pace-the-frontier-part-2) · 2026-11-30
