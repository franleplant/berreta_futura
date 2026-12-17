# Welcome Qwen 4: Cutting-edge intelligence on-device

Berreta Futura · 2026-12-06 · MODEL CARD · merve, Adina Yakefu, Pedro Cuenca, Albert Villanova del Moral, Jun Kim, Anton Vlasjuk, Xuan-Son Nguyen, ben burtenshaw, Aritra Roy Gosthipaty, Alvaro Bartolome

[Article](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

- [The architecture](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#section-the-architecture)
- [Running it](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#section-running-it)
- [Reinforcement learning for cyber defense](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#section-reinforcement-learning-for-cyber-defense)
- [Demos](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#section-demos)
- [Deployment](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#section-deployment)

Qwen4-35B-A3B by the Alibaba Qwen Team is out on Hugging Face under Apache-2.0. It is a natively multimodal Mixture-of-Experts model: ~35B main parameters, ~3.8B active per token, plus ~20.5B per-layer n-gram embedding (PLE) parameters, ~56B in total. It reads text, image, and video, writes text, and holds a 1M-token context. We collaborated with the Qwen Team to ship day-0 support across transformers, llama.cpp, Llama App, vLLM, SGLang, MLX, Inference Providers, and Inference Endpoints. It punches way above its size: comparable to the much larger Qwen 3.8 Flash Next, or even better in some tasks.

## The architecture

The text decoder repeats one four-layer pattern ten times. The first three layers use Gated DeltaNet, which updates a fixed-size memory as it reads each token. The fourth uses Qwen Sparse Attention (QSA), which lets the current token look back at individual tokens anywhere in the context.

To decide where to look, a small indexer groups tokens in fours and averages their keys. Each query picks up to 512 groups, so attention reads up to 2,048 selected tokens, plus at most three from the last unfinished group.

Each token starts with four copies of its 2,048-dimensional embedding, which become four residual streams. Before each attention or MoE block, learned gates mix the streams into one input. The eight selected experts and the shared expert produce one output, and each stream adds a scaled copy of it, the scale set by its own gate.

The second decoder layer holds the PLE table, 20.5B parameters in all. Each token reads only 16 rows of it: eight encode the last two tokens, eight the last three. The layer joins them, gates their contribution to each stream, and mixes in nearby patterns with a short convolution.

For vision, a ViT reads 16 × 16 patches and merges each 2 × 2 group into one visual token. Video is sampled at 2 frames per second, in pairs; every patch attends to every other patch within its pair.

## Running it

Reasoning effort takes four values, `"xhigh"`, `"high"`, `"low"`, or `"off"`, and defaults to high. In transformers, pass it to `apply_chat_template`; on vLLM and SGLang, pass it through `chat_template_kwargs`.

**llama.cpp** gets three quants: `Q4_K_M`, `Q6_K`, and `Q8_0`. MTP speculative decoding works out of the box. With 3 draft tokens, generation speed rose 22% on an Apple Silicon M5 with the Q4 quant:

```sh
llama serve -hf ggml-org/Qwen4-35B-A3B-GGUF:Q4_K_M --spec-type draft-mtp --spec-draft-n-max 3
```

**MLX:** oMLX uses custom Metal kernels for QSA and the gated residual, and supports image input, MTP, and PLE offloading to SSD. mlx-lm support for the language model is on its way to the official repository.

**vLLM and SGLang** serve the BF16 checkpoint on a single H200 141GB with MTP, tool calling, and reasoning enabled. In our benchmarks:

- vLLM: ~330 tokens/s for a single request (~90 ms to first token), ~2,660 output tokens/s across 64 concurrent requests.
- SGLang: ~260 tokens/s (~80 ms to first token), ~2,180 output tokens/s across 64 concurrent requests.

Both expose an OpenAI-compatible API.

## Reinforcement learning for cyber defense

We used TRL's `AsyncGRPOTrainer` to train a LoRA adapter that triages security alerts and cites evidence. vLLM samples several replies per alert. A reply earns 1 when its label and citations match the analyst's criteria, 0 otherwise; the verifier also adds a small bonus for fewer tool calls. GRPO updates the adapter from the relative rewards within each group.

Mean training reward trended slightly upward. On the same 12 held-out CyberDefense Bench tasks, the base model passed 4/12, the update-50 adapter 6/12, and the update-100 adapter 3/12. The earlier checkpoint performed best on this sample, even as training reward rose.

## Demos

With the Pi coding agent and some skills, Qwen4-35B-A3B made an introduction video for a speculative decoding benchmarking tool, and a slide deck on llama.cpp and Llama App, after asking us follow-up questions about density and audience. With no skills, it generated a cinematic flight over mountains and clouds.

## Deployment

- **AWS SageMaker AI:** FP8 checkpoint on `ml.p5.4xlarge` (1 × H100 80GB), with LMCache disabled because it doesn't support the hybrid attention layers.
- **Google Cloud:** `a3-highgpu-2g` (2 × H100 80GB).
- **Inference Endpoints:** BF16 or FP8 on 1 × H200 141GB, via `hf endpoints catalog deploy`.
- **Dell Enterprise Hub:** on-premises, so you need access to a Dell AI Server.

When you're done on a managed cloud, delete the resources to stop paying for the instance.

Figure · [Qwen4-35B-A3B architecture showing text and vision inputs, sparse attention, gated residual connections, and expert routing."](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#figure-figure-1)

Figure · [Eight Frontier List benchmarks comparing Qwen4-35B-A3B, Qwen3.8-Flash-Next, Qwen3.8-27B, and Inkling2 Mini.](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#figure-figure-2)

Figure · [Alert triage training loop in which Qwen4 with LoRA samples replies, a verifier checks labels and evidence, and GRPO updates the adapter.](https://berreta.franleplant.com/027/welcome-qwen-4-cutting-edge-intelligence-on-devi/#figure-figure-3)

## Original sources

- [Welcome Qwen 4: Cutting-edge intelligence on-device](https://huggingface.co/blog/qwen4) · 2026-12-04
