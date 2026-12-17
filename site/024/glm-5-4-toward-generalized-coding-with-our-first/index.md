# GLM-5.4: Toward Generalized Coding

Berreta Futura · 2026-11-30 · MODEL CARD · Z.ai

[Article](https://berreta.franleplant.com/024/glm-5-4-toward-generalized-coding-with-our-first/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [Why loop](https://berreta.franleplant.com/024/glm-5-4-toward-generalized-coding-with-our-first/#section-why-loop)
- [Three changes at 750B](https://berreta.franleplant.com/024/glm-5-4-toward-generalized-coding-with-our-first/#section-three-changes-at-750b)
- [Evidence](https://berreta.franleplant.com/024/glm-5-4-toward-generalized-coding-with-our-first/#section-evidence)
- [Generalized Coding](https://berreta.franleplant.com/024/glm-5-4-toward-generalized-coding-with-our-first/#section-generalized-coding)
- [Open questions](https://berreta.franleplant.com/024/glm-5-4-toward-generalized-coding-with-our-first/#section-open-questions)

GLM-5.4 is our first flagship model built on the Loop Transformer architecture. It runs 28 layers of the GLM-5 base model for two iterations, reasoning more deeply without adding parameters, and reaches intelligence levels comparable to 2T-3T parameter models. It marks the start of Generalized Coding, where code becomes the foundation for a much wider range of tasks. It still tends to get caught in overly long "marathon thinking" loops, though this prolonged reflection does consistently improve accuracy beyond its parameter count. It is available to all GLM Coding Plan users. The Model API follows the security assessment, and we plan to open-source the weights after safety hardening.

## Why loop

Memory-intensive tasks benefit from more parameters. Reasoning-intensive tasks benefit from more effective compute. Software engineering, cybersecurity, 3D modeling and physical control are ultra-long-chain reasoning tasks, and stacking parameters and memorizing data cannot solve them.

In a Loop Transformer, a group of weight-shared layers runs for several iterations, each refining the hidden states of the last. The idea goes back to the 2018 Universal Transformer, but looped models trained from scratch still lag unshared models under the same pre-training budget. Instead of pre-training from scratch, we adapted an already pre-trained base through continued training, at relatively small compute overhead.

## Three changes at 750B

**Gated updates.** Overwriting hidden states between passes makes activation norms blow up. Per-token gates for each iteration write updates back proportionally. The first pass builds global context and writes conservatively; the second opens the gates to refine. On harder tokens, the first pass writes more aggressively.

**Hybrid KV cache.** The second loop reuses the sparse KV selected in the first and keeps its own new KV only within a sliding window. An extra loop costs one sliding window, not a full context cache. At 1M context, this keeps the deployment cost increase over GLM-5.3 well under control.

**Index reuse.** The second loop reuses the first loop's sparse attention indices. This adds zero indexing overhead and performs nearly identically to recomputing them.

## Evidence

We validated the loop at 1B, 4B, 30B and 750B. On a 30B model with the same architecture as the 750B base, an iso-parameter comparison with only ~10% more training compute showed clear gains (after 200K long-context SFT, thinking mode on). The largest gains came in math, scientific reasoning and long-context tasks. On most benchmarks, such as GPQA-Diamond and MMLU-Pro, average output length dropped 10–14%, mostly from shorter chains of thought. In effect, part of the reasoning shifts from the written tokens into the hidden depth of the loop.

The model reaches up to 200 tokens/s off-peak and 70–80 tokens/s at peak. This required co-design with our inference infrastructure, including fused core kernels.

## Generalized Coding

Driven by improvements in coding and vision, GLM-5.4 writes code to generate and edit videos, build complete games, and handle 3D modeling and mechanical design. Examples: a self-narrated music video, a 6-axis robotic arm modeled in FreeCAD, and an interactive bird-watching scene built from mathematical geometry and custom GLSL shaders.

## Open questions

We are exploring adaptive compute, so harder tokens get more iterations, and how returns behave as loop count and model size grow. We are pursuing both depth and size. Our next, significantly larger model will be ready soon.

## Original sources

- [GLM-5.4: Toward Generalized Coding with Our First Loop Transformer](https://z.ai/blog/glm-5.4) · 2026-11-23
