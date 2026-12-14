---
source_ids:
- inkling-2-mini-base-948589d0
content_mode: model_card
label: MODEL CARD
---


Today we are releasing Inkling 2 Mini Base, the checkpoint from which Inkling 2 Mini was post-trained, to support open research into model character and alignment. It is a base model: it doesn't answer like an assistant, it only continues the text it is given. It shares Inkling 2 Mini's 26.4B-parameter looped Mixture-of-Experts architecture, and its weights are open on Hugging Face and Tinker.

## What a base model is

We divide training into three stages:

- **Pretraining:** the model predicts the next token across trillions of tokens of text, code, and images. Its product is a base model.
- **SFT / midtraining:** next-token prediction on curated data, such as conversations, reasoning traces, and agentic rollouts, teaches the model to follow instructions, reason step by step, and use tools.
- **Reinforcement learning:** long rollouts train goal-directed reasoning and behavioral alignment.

A base model behaves more like autocomplete than a chatbot. Asked "What is the capital of France?", it will likely not answer "Paris." It may continue with more questions, a worksheet, or a Q&A page, whatever it thinks comes next. Nor does it separate its response from a scratchpad; that is learned in post-training.

## Why release it

When you fine-tune a post-trained checkpoint, you're inheriting the persona and response format the developer trained into it. That helps if you want a ready assistant. It can get in the way if you want something different, or want to study post-training itself.

We hope researchers will use it for:

- **Custom characters and non-assistant personas**, including simulated worlds.
- **Midtraining and post-training science:** testing SFT recipes, RL algorithms, and alignment techniques against a clean starting point.
- **Base-model exploration:** looming, sampling diverse continuations, and probing raw priors, which requires a distribution not narrowed by RL.

## The model

It uses 3.4B active parameters per token, 5.4B across its three passes. After initial pretraining, we pruned two-thirds of the experts, then recovered the lost capacity by distilling from a larger internal base model. This checkpoint is the end of that healing.

So its token distribution partly reflects the teacher's, not only the pretraining data's. Because it hasn't been post-trained, its behavior remains diverse: it adapts to prompts and varies across repeated samples instead of collapsing toward a fixed attractor state.

Architecture details, safety considerations, and limitations are in the model card.

## Getting it

It is meant for fine-tuning and research, not out-of-the-box chat.

- **Hugging Face:** weights under Apache 2.0.
- **Tinker:** sampling and LoRA fine-tuning, with getting-started examples and base-model recipes in the Tinker docs and Cookbook.

Researchers interested in larger base models, such as Inkling 2 Small Base, can contact us.
