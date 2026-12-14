---
source_ids:
- interpreting-inkling-2-mini-b6d3e80f
content_mode: brief
label: BRIEF
---

In Inkling 2 Mini, released today by Thinking Machines, our preliminary findings show that looped layers can write to themselves, or read from “future” layers. The last layers of each block seem to tag activations so that later layers know which blocks to read from. One coordinate, d<sub>2027</sub>, occupies on average 46% of the activation’s squared norm; it surges at layer 18 in the first two loops, which we believe prepares later loops to read from Block 3, and spikes negative in the third, presumably because the model does not expect any future loops. Logit-lens does not work well except in the final few layers per loop; tuned-lens and coda-lens work very well. These are early results, and there is much more science to be done, including in NDIF’s Looped Lens Challenge.
