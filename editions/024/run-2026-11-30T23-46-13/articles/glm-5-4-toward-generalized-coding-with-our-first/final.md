---
source_ids:
- glm-5-4-toward-generalized-coding-with-our-first-f1db7ce9
content_mode: model_card
label: MODEL CARD
---


GLM-5.4 is our first flagship model built on the Loop Transformer architecture. It loops 28 layers of the GLM-5 base model for two iterations and reaches intelligence levels comparable to 2T-3T parameter models. It marks the start of Generalized Coding, where code becomes the foundation for a much wider range of tasks. It still tends to get caught in overly long "marathon thinking" loops, though this prolonged reflection consistently improves accuracy beyond its parameter count.

## Why loop

Memory-intensive tasks benefit from more parameters; reasoning-intensive tasks benefit from more effective compute. Large-scale software engineering, cybersecurity, 3D modeling and physical control are ultra-long-chain reasoning tasks. Stacking parameters and memorizing data cannot solve them.

In a Loop Transformer, a group of weight-shared layers runs for multiple iterations, each pass refining the hidden states of the last. The network grows deeper; the parameter count does not. The idea dates to the 2018 Universal Transformer, but looped models trained from scratch still lag behind unshared models under the same pre-training compute budget. So we adapted an already pre-trained base model through continued training, raising the intelligence ceiling with a relatively small compute overhead.

## Three changes at 750B

**Gated progressive updates.** Overwriting hidden states in a loop makes activation norms blow up across iterations, and downstream layers receive representations outside their expected scale. We added independent per-token gates for each iteration. After training, the first pass builds global context and writes conservatively; the second reuses that state and opens the gates to write full updates. On harder tokens, the first pass writes more aggressively.

**Hybrid KV cache.** A full cache per iteration multiplies memory by the loop count. Instead, the second loop reuses the sparse KV selected in the first pass and keeps its own new KV within a sliding window; the two streams can overlap at the same positions. An extra loop costs one sliding window rather than a full context cache, which at 1M context keeps the deployment cost increase over GLM-5.3 well under control.

**Sparse attention index reuse.** The second loop reuses the first loop's attention indices, adding zero indexing overhead. Our experiments show this performs nearly identically to recomputing them.

## Evidence

We validated the architecture across 1B, 4B, 30B and 750B base models. On a 30B model with the same architecture as our 750B base, an iso-parameter comparison with only ~10% more total training compute showed clear gains (evaluated after 200K long-context SFT, thinking mode enabled):

- The largest gains show up in math, scientific reasoning and long-context tasks.
- Across most benchmarks, such as GPQA-Diamond and MMLU-Pro, average output length drops by 10–14%, mostly from shorter chains of thought. Part of the reasoning shifts from explicit output tokens into the implicit depth of the loop.

GLM-5.4 reaches up to 200 tokens/s off-peak and 70–80 tokens/s at peak load. This required close co-design with our inference infrastructure, including fused core kernels.

## Generalized Coding

Driven by improvements in both coding and vision, GLM-5.4 can write code to generate and edit videos, build complete games, and handle 3D modeling and mechanical design. Examples include "Hello World," its self-narrated music video; a 6-axis robotic arm modeled in FreeCAD; a complete game with movement, physics, maps, combat and art assets; and an interactive 3D bird-watching experience built from pure mathematical geometry and custom GLSL shaders. GLM-5.4 is just the starting point.

## Open questions

We plan to open-source the weights responsibly after completing necessary safety hardening. We are exploring adaptive compute, so harder tokens dynamically get more iterations, and how the returns of looping behave as loop count and model size keep growing. We are pursuing both depth and size. Our next, significantly larger model will be ready soon.
