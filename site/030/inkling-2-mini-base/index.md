# Inkling 2 Mini Base

Berreta Futura · 2026-12-14 · ARTICLE · Thinking Machines Lab

[Article](https://berreta.franleplant.com/030/inkling-2-mini-base/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

- [What a base model is](https://berreta.franleplant.com/030/inkling-2-mini-base/#section-what-a-base-model-is)
- [Why release one](https://berreta.franleplant.com/030/inkling-2-mini-base/#section-why-release-one)
- [The model](https://berreta.franleplant.com/030/inkling-2-mini-base/#section-the-model)
- [Getting started](https://berreta.franleplant.com/030/inkling-2-mini-base/#section-getting-started)

Today we are releasing Inkling 2 Mini Base, the checkpoint from which Inkling 2 Mini was post-trained, to facilitate open research into model character and alignment. A base model doesn't answer; it continues. It predicts the next token of whatever text it is given, which lets researchers study what models are like without assistant training. The weights are open, under Apache 2.0, on [Hugging Face](https://huggingface.co/thinkingmachines/Inkling-2-Mini-Base) and [Tinker](https://thinkingmachines.ai/tinker/).

## What a base model is

Training has three stages:

- **Pretraining** teaches next-token prediction over trillions of tokens of text, code, and images. Its product is a base model.
- **SFT / midtraining** on curated conversations, reasoning traces, and agentic rollouts teaches the model to follow instructions, think step by step, and use tools.
- **Reinforcement learning** on long rollouts trains goal-directed reasoning and behavioral alignment.

Asked "What is the capital of France?", a base model will likely not say "Paris." It might carry on with more questions, a multiple-choice worksheet, or a Q&A page, whatever it thinks comes next. Nor does it separate its response from a chain-of-thought scratchpad; that is learned in post-training.

## Why release one

When you fine-tune from a post-trained checkpoint, you inherit the persona and response format the developer trained into it. That helps if you want a ready-to-use assistant. It gets in the way if you want something different, or want to study how post-training works.

We are especially excited to see it used for:

- **Custom characters and non-assistant personas**, including simulated worlds.
- **Midtraining and post-training science:** testing SFT recipes, RL algorithms, and alignment techniques from a clean starting point.
- **Base-model exploration:** looming, sampling diverse continuations, probing raw priors. This needs an output distribution RL hasn't narrowed.

## The model

It shares Inkling 2 Mini's 26.4B-parameter looped Mixture-of-Experts architecture: 3.4B active parameters per token, 5.4B total active across three passes.

After initial pretraining, we pruned two-thirds of the experts and recovered the lost capacity by distilling from a larger internal base model. This checkpoint is the end of that healing. Its token distribution therefore partly reflects the teacher's, not just the pretraining data's. But since it hasn't been post-trained, its behavior is still diverse: it adapts to different prompts and varies across repeated samples instead of collapsing towards a fixed attractor state.

Architecture details, safety considerations, and limitations are in the [model card](https://thinkingmachines.ai/model-card/inkling-2-mini-base/).

## Getting started

It is meant for fine-tuning and research, not out-of-the-box chat. Download the weights on Hugging Face, or sample and run LoRA fine-tuning on Tinker; the [Tinker docs](https://tinker-docs.thinkingmachines.ai/) and [Cookbook](https://github.com/thinking-machines-lab/tinker-cookbook) include base-model recipes. For larger base models, such as Inkling 2 Small Base, please reach out.

## Original sources

- [Inkling 2 Mini Base](https://thinkingmachines.ai/news/inkling-2-mini-base/) · 2026-12-11
