---
source_ids:
- returning-to-the-neuron-basis-for-interpretabili-7b8930d0
content_mode: brief
label: BRIEF
---

We find that the three objections that turned interpretability away from neurons are weaker than assumed. Judged by what a neuron adds to the residual stream, not only by what makes it fire, it rarely adds two unrelated concepts at once: about 1% or fewer of the signed directions we sampled. We still found 35 such neurons, including a Llama neuron that adds both Elon Musk and protein translation, and these appear to be the first reported.

Neurons write in an approximately fixed basis. Moved to any layer before the last tenth of the model, an output vector still raises its word more than a random direction at 90 to 98% of concept-layer pairs. When a concept seems to change with depth, it is likely because later neurons add new facets of it. Facts look distributed because most answers are reached by several recall paths, so removing one of the 18 facts we traced usually took many neurons (44 to 273 for 15 of them). Yet removing only interpretable neurons, related to the fact or correlated with it, was enough. A fact can be scattered and still be legible. Once a fact is removed, the model answers with what it still knows, such as Jane Austen for *Jane Eyre*.

Our results cover models of 8 to 32 billion parameters, and readability under the J-lens is only a proxy for interpretability. A scaling study is a natural follow-up. In the companion post, we use neurons chosen from their readouts for detection and steering, and to find unwanted behavior that finetuning and unlearning introduce.
