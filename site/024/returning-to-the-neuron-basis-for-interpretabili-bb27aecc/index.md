# The Neuron Basis, Part 2: Neurons for Safety

Berreta Futura · 2026-11-30 · BRIEF · Jasmine Shone, Lisa Dunlap

[Article](https://berreta.franleplant.com/024/returning-to-the-neuron-basis-for-interpretabili-bb27aecc/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

A model's own MLP neurons, chosen without labels or training, work as detectors and steering vectors. Neurons picked from their readouts and activation descriptions generally detect harmful text better than keyword or similarity search, though usually less well than probes trained on labeled examples, and they steer a chatbot about as well as trained steering vectors: both produce the target behavior in 21% of responses. Comparing each neuron of a finetuned model with its base version also helps auditing. On 58 adapters with a hidden behavior, a Claude auditor that reads the neurons aligned with the update names the behavior in 75% of audits, against 40% from outputs alone. The model organisms are mostly short finetunes and LoRAs; longer training may build new features instead, and we have not tested it.

Most unlearning methods we tested appear to hide hazardous knowledge rather than remove it. Of 23 WMDP-cyber checkpoints, 14 still rank the correct answer first under cloze scoring for most questions the base model got right, even when multiple-choice accuracy is near chance. The methods that do well on the standard test appear to implement a backdoor: cyber text is the trigger, and the behavior is a few neurons firing and disrupting the answer. In most circuit-breaker, K-FADE, RMU-LAT and RMU checkpoints, restoring a few dozen of roughly 460,000 neurons brings back about half or more of the lost facts.

A method applied after training may therefore be unable to make a model forget cyber knowledge in a way that generalizes beyond the forget set. Approaches that isolate knowledge during training may be necessary instead.

## Original sources

- [Returning to the Neuron Basis for Interpretability, Part 2: Using Neurons For Safety Applications](https://alignment.anthropic.com/2026/neuron-basis-applications/) · 2026-11-23
