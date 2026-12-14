---
source_ids:
- introducing-theta-b5c656f2
content_mode: article
label: ARTICLE
---

Theta is a 3B-parameter model that learns from neural networks themselves. We trained it on the weights of 50,000 curated open-weight models from Hugging Face. It encodes any network into a compact latent space and decodes it back into working weights, at 2× compression. That space is smooth and differentiable: you can move a network through it with gradients, in seconds, on one GPU. Theta was pretrained only to reconstruct weights. Even so, it sorts models by domain, reconstructs networks it never saw, and trains a small CIFAR-10 CNN to 66% test accuracy in 2.8× fewer steps than Adam on the weights. The largest Theta does best on most tasks, though not on all.

## Why weights

Weight Space Programming [4] showed that a frontier LLM can read, edit and write network weights. It reads them as text, at about two tokens per weight. Reading every weight of even a small language model would take hundreds of millions to billions of tokens, far more than ordinary fine-tuning costs.

A model designed to treat weights as a data modality could change how networks are trained, adapted, or used at inference. The research community has converged on this idea for years, but no such model existed at scale. Our nearest predecessor used about 2,000 vision models and a deterministic autoencoder. Theta takes the idea to 50,000 models from every domain and to 3B parameters, and adds a variational latent space and text conditioning.

## Turning weights into tokens

We slice every weight matrix into tokens of 256 weights, row by row, so that each neuron's incoming weights stay together. A short last token is zero-padded. Each token records its `[row, column]` position. A ResNet-50 becomes roughly 100k tokens.

The size 256 is a trade-off. Below it, cost grows rapidly. Above it, the savings flatten while each token gets harder to model. The original ViT's 16 × 16 patch is the same 256 and faced the same choice.

We do not build in permutation symmetry. The collection holds 2,345 architecture classes, 1,333 of them occurring once, and Theta generally sees each model only once. So we let it learn the symmetries implicitly. Other fields find that built-in equivariance helps less as data and compute grow.

## Architecture

Theta is a transformer autoencoder built on SANE:

- **Windows.** Encoder and decoder attend over windows of 2,048 tokens.
- **Bottleneck.** Each 256-weight token compresses to a 128-d Gaussian latent.
- **LAPE.** A text encoder embeds each tensor's name and shape, such as `blocks.0.mlp.fc1.weight, shape: (1536, 384)`. This tells Theta which kind of layer a token comes from, across thousands of naming conventions.
- **Text conditioning.** A description of the model conditions the decoder. It is dropped for 10% of samples, so the decoder also works without one.
- **Loss.** Reconstruction MSE plus a β-weighted KL term.

## Data

We started from more than 3.2 million Hub models and kept the 934k that store safetensors weights with a parameter count. Each candidate got a quality score built from popularity, originality, influence and documentation. We kept the top 50,000, balanced as text 20,000, vision 15,000, VLM 5,000 and other 10,000.

The collection totals about 170B weight tokens and covers 55 of the 57 official pipeline tasks. The median model has 282M parameters, and most models are capped at about 3B.

Our evaluation networks are small, but the Hub's strongest models are larger, so we include larger models for diversity. Curation stores roughly 8× less than all ~600k models under 3B. In preliminary benchmarks, it trained as well as or better than the uncurated collection.

## Training

We trained three sizes, 200M, 1B and 3B. Each ran 80,000 steps, about one pass over the collection, on a single 8 × H100 node. The 3B took 9 days 11 hours in fp8. Almost every window is new when Theta sees it, so training loss behaves like held-out loss. Final losses were 0.328, 0.236 and 0.165.

## Results

**Embedding.** We take the mean of a model's latents as a single fingerprint. In Theta-3B's space, a model's nearest neighbour shares its domain 94.3% of the time and its model family 90.9%. The mean of raw weight tokens scores 89.5% and 86.0%. Raw tokens already score high because fine-tunes of one base model sit together in any space. Theta adds a few points without being trained for that, while also compressing.

**Reconstruction.** We encode and decode each network without a description, then recompute BatchNorm statistics. Three of the six vision networks come from our own zoos, which Theta never saw. The ImageNet ones may be in the training set. Theta trains in the infinite-data regime, so it should reconstruct both about equally well. Accuracy rises with size on 5 of the 6 networks:

| | Theta-200M | Theta-1B | Theta-3B | Original |
|---|---|---|---|---|
| Six-network average, top-1 | 37.9% | 47.7% | 55.0% | 77.7% |
| ResNet-50, ImageNet | 16.2% | 35.8% | 60.4% | 76.3% |

No size recovers ImageNet ViT-S from the encoder latents.

**Refinement.** We run 10 Adam steps on the latents through the frozen decoder. These steps match the original weights only and use no training data. The six-network averages rise to 44.6%, 55.1% and 65.3%. ResNet-50 reaches 67.4% with the 3B. ImageNet ViT-S stays out of reach for the 200M (0.1%) and the 1B (0.6%), but the 3B brings it to 30.6%. A small GPT-2 improves from a next-token loss of 6.5–7.7 to 5.8–6.3. Its original scores 4.75, and a uniform guess scores 10.8.

A 200M trained four times as long, at about the 1B's compute, beats the shorter 200M but stays below the 1B. At equal compute, the budget is better spent on a larger Theta than on more tokens.

**Latent optimization.** Here we train a network by running Adam on its Theta latents instead of its weights, with `w = w0 + dec(z) − dec(z0)`. Theta was never trained to optimize anything. On the CIFAR-10 CNN (14,666 weights), these are the median steps to reach 66% test accuracy:

| Method | Steps | Speedup |
|---|---|---|
| Adam on weights | 7,934 | 1.0× |
| NiNo | 3,542 | 2.2× |
| Theta-200M, plain | 3,534 | 2.2× |
| Theta-200M, shell constraint | 2,822 | 2.8× |

Theta-3B is close behind at 2.1×. The gains do not yet grow uniformly with size, but the 3B is the fastest on a tiny ViT and a Higgs MLP, at 1.2× fewer steps than tuned Adam.

The trained decoder is what helps. With a random decoder, latent optimization is level with tuned Adam or slower. These counts are steps, not time: a latent step costs 4–6× an Adam step with the 200M and about 40× with the 3B. For contrast, an LLM writing the same CNN's weights itself spent ~38.5k generated tokens and plateaued at 31.8%.

**The KL term.** We added noise to an ImageNet ResNet-18's latents and decoded them. The network decoded by Theta-3B trained with the KL term recovers much earlier as the noise falls. At noise level 0.2 it scores 46.8%, against 29.2% for the same model trained without the KL term. Without noise the two are close, at 66.2% and 64.2%. The KL term costs nothing in reconstruction here, and it widens the region around a network that still decodes to a working one. It also helps latent optimization, at 2.1× against 1.8× fewer steps than Adam.

## Where this leads

Theta is a first step of the kind GPT-1 was for language. One model, pretrained on 50,000 networks without labels, already embeds, refines and trains networks, none of which it was trained for.

We see potential in scaling it and post-training it for specific prompts:

- generating a model for a given dataset
- nowcasting training runs
- distilling large models into small ones
- fingerprinting models across a hub

The models are on Hugging Face and the code examples on GitHub.
