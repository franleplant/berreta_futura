# Introducing Theta. The first foundation model of neural networks.

By Boris Knyazev, Urban Lutz, Damian Falk, David Jin, Aron Asefaw, Léo Meynent, Moritz Grävinghoff, Tobias Ettling, Konstantinos Tzevelekakis, Rico Städeli, Damian Borth · Weight Space Labs: Blog · December 8, 2026

Today's neural networks learn from text, images, or code. Theta learns from the networks themselves by encoding and decoding model weights directly.

[GitHub](https://github.com/weightspacelabs/theta?utm_source=theta-blog&utm_medium=release-post&utm_campaign=theta-release)

[Hugging Face](https://huggingface.co/collections/weightspacelabs/theta?utm_source=theta-blog&utm_medium=release-post&utm_campaign=theta-release)

## In short

- **Theta is the first-of-its-kind foundation model trained on neural network weights directly.** It is the first step toward a new paradigm for training, adapting, and using AI at inference. Theta builds on **Weight Space Learning** [1], the machine learning research area that treats network weights as a data modality.
- **Theta is trained at a scale that has never been done before on weights.** It is a 3B-parameter model trained on 50,000 **curated** open-weight neural networks from a pool of 3.2M+ Hugging Face models. It encodes any network into a compact latent embedding and decodes embeddings back into functional weights.
- **Theta's latent space is smooth and differentiable.** Stable Diffusion [2] and FLUX [3] do not generate or edit pixels directly: they work in the latent space of an autoencoder, where moving a little changes the image in meaningful ways. Theta offers such a latent space for neural networks. **You can move a network through it with gradients, in seconds, on one GPU.** In Weight Space Programming [4], by contrast, an LLM reads weights written out as text and edits them by reasoning about them; that costs millions of tokens per model, and each edit is a discrete guess.
- **Theta is pretrained with an unsupervised objective, similarly to the first pretrained language models (e.g., GPT-1 [5]).** Despite only being pretrained with a standard objective, it already shows multiple capabilities out of the box:
  - **Embed models:** we use Theta to embed **50,000 Hugging Face models** and show that related ones fall together in the latent space. Embedding more models with Theta could change the way we store, retrieve, and infer the lineage of models.
  - **Reconstruct and refine:** Theta reconstructs networks **it never saw** while compressing them 2×. As an example, a reconstructed ImageNet ResNet-50 achieves a top-1 accuracy of 60.4%, and 67.4% after just 10 refinement steps in the latent space (original 76.3%). As Theta is a variational autoencoder, sampling functional networks from the latent may make training of neural networks practically obsolete.
  - **Latent optimization:** Theta lets you **train a network by moving through its latent space**. For example, a small CIFAR-10 CNN reaches 66% test accuracy in **2.8× fewer steps** than with Adam on its weights. Theta was never trained for this. For contrast, writing the same network by an LLM, Weight Space Programming style [4], took ~38k generated tokens and saturated at 31.8% ([latent optimization](https://weightspacelabs.ai/theta#res-lopt)). Scaling and significantly improving latent space optimization may revolutionize training paradigms.

## What Theta can do today

**Embed**

Where does a new model belong?

**94%** of the time, a model's closest neighbor in Theta's latent space is from the same domain (text, vision, audio, …), over all 50,000 training models

**Refine**

Compress a ResNet-50 2×, decode it, refine it.

**67.4%** ImageNet top-1 after only 10 latent-space refinement steps (original 76.3%)

**Train**

Train a CNN by moving through Theta's latent space.

**2.8×** fewer steps to 66% test accuracy than Adam on the weights

## Weights as a new data modality

Strong AI models have always needed long and expensive pretraining, post-training, or fine-tuning. What if we could simply generate the weights of a neural network model?

Recent work on *Weight Space Programming* [4] showed that a frontier LLM, GPT-6 Astra, can do exactly that. Astra edited, evaluated, and reasoned about neural networks directly in weight space. It identified which game an RL policy was trained on from its raw weights, repaired a broken car-driving policy by changing 3.5% of its weights, and synthesized MinAtar game-playing policies from scratch. Remarkable, and to some readers almost unbelievable. But an LLM agent reads weights as text, at about two tokens per weight: repairing the 172k-weight car policy took 355k input tokens in a single turn, and one editing session on a 0.8B-parameter language model accumulated 1.5 million tokens [6]. Reading every weight of even a small language model would take **hundreds of millions to billions of tokens** of a frontier model, far more than ordinary fine-tuning costs. LLM tooling like Python can help to reduce the token budget, but what about specialized weight-space tools for this?

Rather than using a general LLM with off-the-shelf tools, a **model designed to treat weights as a data modality** could change how neural networks are trained, adapted, or even used at inference. The research community has been converging on this idea for years [7, 8, 9], but no such model existed at scale. Until now.

**We introduce Theta, the first foundation model of neural networks.** Theta is a 3B-parameter model trained on 50,000 open-weight models, curated from more than 3.2 million models on Hugging Face. It compresses arbitrary models into a compact latent space in which you can **read and optimize**, as well as potentially **edit and generate**, neural networks.

Theta builds on several years of research in **Weight Space Learning** [1, 10], the study of what can be learned from neural network weights and how. Milestones include predicting a network's accuracy from its weights [11, 12], generating weights with hypernetworks and generative models [13, 14, 15, 16, 17], symmetry-aware architectures for weights [18, 19, 20, 21], datasets of model zoos [22, 23, 24], scaling weight autoencoders to larger and more diverse models [25, 26], learning from models in the wild, such as HuggingSANE [27], aligning weights with the data they were trained on [28], and recently, diffusion over humanoid robot policies [29], and many more. The field is now working toward shared benchmarks [10], and toward charting the millions of public models as one connected atlas [30].

Theta's most direct predecessors are SANE [25] and a follow-up backbone trained on models collected from public hubs instead of lab-made zoos [27]. Falk et al. [27] showed that a weight encoder can learn from the messy, heterogeneous models of Hugging Face, an important stepping stone for Theta. It used about 2,000 vision models and a deterministic autoencoder. **Theta takes the idea to large-scale pretraining** on 50,000 models from every domain and to 3B parameters, and adds a variational latent space and text conditioning.

We are releasing Theta on [Hugging Face](https://huggingface.co/collections/weightspacelabs/theta?utm_source=theta-blog&utm_medium=release-post&utm_campaign=theta-release), with code examples on [GitHub](https://github.com/weightspacelabs/theta?utm_source=theta-blog&utm_medium=release-post&utm_campaign=theta-release), so that everyone can build on top of it and explore new ideas using it.

## Large-scale pretraining on model weights

Our core idea follows the success of pretrained language models such as GPT [5, 31, 32]. That success came from scaling the training data and the model [33, 34], together with research advances that made the scaling work: the Transformer [35], memory-efficient attention [36], and improved optimizers [37]. Scaling at this level is only possible with **unsupervised or self-supervised learning**, where no labels need to be collected. Language models get there with next-token prediction. Theta is instead trained to **reconstruct model weights** from a compressed latent embedding, similar to how masked and variational autoencoders learn from images [38, 39].

### 2.1 A model is worth 256-dimensional tokens

Language models split text into tokens from a vocabulary of frequent character groups. Vision transformers split images into patches [40]. We tokenize weights by slicing every weight matrix into tokens of 256 weights, **row by row, that is neuron by neuron**, so that each neuron's incoming weights stay together. A wide matrix gets several tokens per row, and a row that does not fill its last token is zero-padded. One-dimensional parameters, such as LayerNorm weights, are treated like a single row split into 256-weight tokens. Each token also records its position, `[row, column]`, within its tensor; the layer information is encoded separately using LAPE, our novel language-augmented positional embedding ([Section 2.3](https://weightspacelabs.ai/theta#backbone)).

Every model thus becomes an N × 256 matrix, where N is the sequence length.

**Fig. 1.** Weight tokenization

Each neuron (row) of a weight matrix is cut into 256-dimensional weight tokens. The ViT-S/16 MLP layer shown has 384 incoming weights per neuron, so each neuron becomes two tokens, the second half padded. A whole ResNet-50 (25.6M weights) becomes roughly 100k tokens, and Llama-3.2-1B roughly 4.8M.

![](media/001.png)

**The token size of 256 is not arbitrary.** A larger token shortens the sequence, which makes large models tractable. But it also packs more information into each token and makes learning more difficult. [Fig. 2](https://weightspacelabs.ai/theta#tok-chart) shows the computational side of this trade-off: the memory needed to process a whole network for our three Theta backbones, and the measured time to train Theta-1B with different token sizes. Below 256, the cost grows rapidly; above 256, the savings flatten out while each token gets harder to model. Coincidentally, 256 is exactly the 16 × 16-pixel patch of the original ViT [40], which faced the same trade-off between patch size and sequence length.

**Fig. 2.** Larger tokens make whole networks tractable

Left and middle: GPU memory needed to process an entire network as one sequence vs. token size k (batch 1, bf16, fused cuDNN attention; analytic). Right: measured time to train Theta-1B for 80k steps on one 8×H100 node, with the same 524k weights per step at every token size. In practice Theta trains on windows of 2,048 tokens, so the memory curves describe whole-network processing at inference time and the cost of extending the window.

Estimation details

- Analytic estimates, sequence length L = weights / k (row padding ignored).
- The fused cuDNN / FlashAttention kernels never store the L × L attention matrix [36], so memory grows linearly in L.
- Training memory: activations of ≈34·L·d bytes per layer [41] plus 16 bytes per parameter for weights, gradients, and optimizer state.
- Inference memory: bf16 weights plus the peak activations of one layer (≈12·L·d bytes).
- Dashed lines mark the memory of a single H100 (80 GB) and B300 (288 GB).
- The training-time panel is measured: smaller tokens mean more tokens per step (windows of 4,096, 2,048, and 1,024 tokens for k = 128, 256, and 512) and longer attention.

![](media/002.png)

### 2.2 Permutation and other symmetries

Our tokenization preserves the structure of neurons. But the neurons of a hidden layer can be permuted without changing what the network computes, just as nodes can be permuted in a graph [42, 18]. Many other weight-space symmetries exist, such as rescaling across ReLUs.

These symmetries matter most when learning from a population of models that share one architecture, because the permutations then become the key factors that differentiate the models [43, 44]. This motivated a family of permutation-equivariant weight-space architectures, including neural-graph approaches [18, 19, 20, 21]. Our setting is different. In internet-scale pretraining, Theta sees each model generally only once, and the number of distinct architectures is enormous: our collection contains **2,345 unique architecture classes** among the 41,479 models that declare one in their metadata, and 1,333 of these classes occur only once. We therefore let Theta learn the symmetries implicitly. Computer vision and other fields point the same way: the benefit of built-in invariance or equivariance, such as rotation-equivariant convolutions [45], shrinks as data and compute grow [46, 47, 48].

### 2.3 Backbone

Theta is a **transformer autoencoder** built on SANE [25], scaled up and simplified to standard components:

- **Encoder and decoder.** A symmetric pair of pre-norm transformer stacks [35] that attend over windows of 2,048 weight tokens, i.e., 2,048 × 256 = 524k weights per window.
- **Bottleneck.** Each 256-dimensional weight token is compressed to a 128-dimensional latent, a 2× compression of the raw weights. In our default variational version (cVAE), the encoder predicts a Gaussian posterior and latents are sampled during training [38].
- **Positions.** Each token's `[row, column]` index is encoded with projected sinusoids. Both encoder and decoder also see **LAPE**, our novel language-augmented positional embedding: the tensor's name and shape, for example `name: blocks.0.mlp.fc1.weight, shape: (1536, 384)`, are embedded by a text encoder and concatenated to the position code. LAPE serves as both the layer embedding, since the layer index is usually part of the module name, and the shape information; it tells Theta which kind of layer each token comes from, across thousands of naming conventions.
- **Text conditioning.** A 512-d embedding of the model's description conditions every decoder block through adaptive LayerNorm (AdaLN) [49]. The description is dropped for 10% of training samples, so the same decoder also works unconditionally, as in classifier-free guidance [50]. In this post, we focus on unconditional generation; however, text conditioning helps guide pretraining in either case.
- **Loss.** Reconstruction MSE, with the weights of each batch standardized by the batch's own statistics, similar to [27], which keeps the loss on a comparable scale across batches, plus a β-weighted KL term for the cVAE.

**Fig. 3.** Theta's architecture and the two signals that condition it

The encoder compresses every 256-weight token into a 128-d Gaussian latent and the decoder expands it back, a 2× compression drawn as the narrowing and widening stacks. Highlighted are the conditioning signals. **①** A text description of the model modulates every decoder block through AdaLN. It is dropped for 10% of samples, so the decoder also works without a prompt. **②** Every token's position code, its sinusoidal `[row, col]` index concatenated with LAPE (a text embedding of the tensor's name and shape, which also identifies the layer), goes into both stacks. This is how Theta knows which kind of layer each token belongs to.

![](media/003.png)

## Dataset: Quantity vs. Quality

Hugging Face hosts more than **3.2 million models** (our snapshot as of November 11, 2026). It is a remarkable resource, with excellent models in every domain. As candidates we take the 934k models that store their weights in safetensors with the parameter count in their metadata, the format that is fastest and most reliable to read at this scale. We have developed a quality metric to score every candidate (below) and keep the **top 50,000**, balanced over four domains.

**Fig. 4.** From 3.2 million uploads to 50,000 curated training models

Models remaining after each step of curation and quality assessment (linear scale).

The Hub keeps growing, and its models keep getting bigger. The number of new models per year is leveling off: 1.10M in 2025, and about 1.13M projected for 2026. **The weights they contain are growing significantly faster**, though. In tokens of 256 weights, uploads went from 0.4T in 2023 to 3.3T in 2024, 7.5T in 2025 and about 20T projected for 2026: more than doubling every year, which appears to be exponential. The median model with safetensors weights grew from 125M parameters in 2022 to 1.5B in 2026. Half of these models have at least 1B parameters. The Hub is also a rich family tree: 29% of all models declare a parent model (11.5% fine-tunes, 10.4% adapters, 6.3% quantized copies, 0.5% merges), a structure that makes it possible to chart the world's models as one connected atlas [30].

**Fig. 5.** The Hugging Face Hub, 2022–2026

2026 covers January to November 11; the dashed outline projects it to the end of the year at the same rate. Weight tokens count only the models whose safetensors weights declare a parameter count (933,618 of 3.23M repositories).

The curated collection totals about 170B weight tokens and spans four sub-collections: text, vision, vision-language (VLM), and “other”, which covers speech, audio, RL policies, time series, and more. Every model appears exactly once, and every sub-collection is limited to models of up to about 3B parameters (although a few larger models still make it into our dataset due to wrong metadata).

**Fig. 6.** Four domains, 50,000 models

Models per sub-collection

The collection covers **55 of the 57 official Hugging Face pipeline tasks**. Text generation and image classification dominate, as they do on the Hub, but the long tail is broad: 38 more tasks, from depth estimation to graph ML, are not shown below.

**Fig. 7.** What the models do

Models per pipeline task, top 20 of 58, colored by sub-collection

Data table

| task | Text | Vision | VLM | Other | total |
|---|---|---|---|---|---|
| text-generation | 10,969 | – | 574 | – | 11,543 |
| image-classification | – | 7,585 | – | – | 7,585 |
| text-to-image | – | 5,423 | – | – | 5,423 |
| image-text-to-text | – | – | 3,701 | – | 3,701 |
| automatic-speech-recognition | – | – | – | 2,969 | 2,969 |
| text-classification | 2,485 | – | 12 | – | 2,497 |
| sentence-similarity | 1,614 | – | 21 | – | 1,635 |
| token-classification | 1,575 | – | – | – | 1,575 |
| fill-mask | 1,115 | – | – | – | 1,115 |
| feature-extraction | 909 | – | 148 | – | 1,057 |
| audio-classification | – | – | – | 706 | 706 |
| translation | 511 | – | 7 | – | 518 |
| object-detection | – | 502 | – | – | 502 |
| reinforcement-learning | – | – | – | 458 | 458 |
| image-feature-extraction | – | 437 | – | – | 437 |
| text-to-speech | – | – | – | 427 | 427 |
| time-series-forecasting | – | – | – | 420 | 420 |
| text-to-audio | – | – | – | 328 | 328 |
| image-to-text | – | – | 327 | – | 327 |
| question-answering | 294 | – | 4 | – | 298 |

Another 4,316 models in “other” have no pipeline tag at all, mostly T5, Llama, and OLMo checkpoints whose tag is missing from the model card.

### 3.1 Model sizes

Models range from 3.6 thousand to tens of billions of parameters, with a median of 282M. Compared with the Hub, our collection leaves out the 7B–70B LLM checkpoints, which are well represented on the Hub but beyond the sizes we target for the first model, and covers the range up to a few billion parameters more evenly.

**Fig. 8.** Theta's training set vs. the Hub, by model size

Share of models in each size bin. Hub: the 934k models with safetensors weights and a parameter count in their metadata. Theta: the 50,000 curated models.

Within the collection, vision is the most bimodally distributed domain ([Fig. 9](https://weightspacelabs.ai/theta#size-chart): its median of 86M parameters sits at the bottom of a box that reaches 2.6B): most image classifiers are small, while the diffusion models (about a third of the vision set) sit in the billions.

**Fig. 9.** How big the training models are

Parameters per model (log scale). Bar: 25th–75th percentile; whisker: 10th–90th; tick: median; dots: min and max.

Data table

| sub-collection | n | mean | median | min | p10 | p25 | p75 | p90 | max |
|---|---|---|---|---|---|---|---|---|---|
| Text | 20,000 | 701M | 346M | 4.4K | 66.6M | 124M | 1.1B | 1.79B | 13.2B |
| Vision | 15,000 | 1.21B | 85.8M | 21.8K | 25.8M | 79M | 2.57B | 3.35B | 16.9B |
| VLM | 5,000 | 837M | 334M | 19.9K | 202M | 202M | 1.17B | 2.21B | 14.9B |
| Other | 10,000 | 640M | 315M | 3.6K | 36.3M | 94.6M | 880M | 1.56B | 72.1B |
| All | 50,000 | 855M | 282M | 3.6K | 41.6M | 85.9M | 1.25B | 2.7B | 72.1B |

### 3.2 Curation and scoring

Not every model uploaded is equally valuable for learning, so we curate the collection. Each candidate model gets a quality score we developed, which averages four equally weighted categories, built from eleven key signals:

- **Popularity**: all-time downloads, likes, and trending score.
- **Originality**: how distinctive the model card is (template cards score lower) and whether it links to an arXiv paper.
- **Influence**: how many models derive from it, and whether it is a base model.
- **Documentation**: reported evaluation results and core metadata (library, task, datasets, architecture).

We also leave out duplicate re-uploads, quantized checkpoints, models from libraries we cannot read yet, and checkpoints above 200 GB.

**Why not mostly small models?** The networks we currently evaluate on are small: CNNs with about 15k weights, and ResNets and ViT-S with 11–26M. More training models of that size would bring the collection closer to this target distribution. On the Hub, though, most models and most of the activity are at larger sizes ([Fig. 8](https://weightspacelabs.ai/theta#hubsize-chart)), where the community builds and shares its strongest models. To reach 50,000 high-quality models across all domains, we therefore also include larger ones, up to about 3B parameters. More models also mean more diversity: more architectures, tasks, and domains for Theta to learn from.

**Fig. 10.** Quality score barely depends on model size

All 50,000 models: overall quality score vs. parameters. Cell shade = number of models; line = median score per size bin; band = 25th–75th percentile.

#### Curation effect

Curation also **saves storage**. The 50,000 curated models make up about 170B tokens of 256 weights, roughly 90 TB in float16 or 175 TB in float32, the two formats most checkpoints are stored in. All ~600k models under 3B parameters with safetensors weights add up to about 1.3T tokens, 0.7–1.4 PB: roughly 8× more to store and stream. In our preliminary benchmarks, training on the curated collection gave better or comparable performance to training on our uncurated collection.

## Scaling dimensions

Along with **[Theta-3B](https://huggingface.co/weightspacelabs/theta-3B)**, we also release two smaller models, **[Theta-200M](https://huggingface.co/weightspacelabs/theta-200M) and [Theta-1B](https://huggingface.co/weightspacelabs/theta-1B)**, each trained on 170B tokens. For a more detailed analysis, the [results section](https://weightspacelabs.ai/theta#results) compares all three backbones, trained on the full collection.

### 4.1 Training details

Every run trains for **80,000 steps of 1,024 windows × 2,048 tokens**, which is 168B tokens: about one pass over the full collection (≈170B tokens).

- **Optimizer:** Muon [37] (lr 2e-3) for weight matrices and AdamW for everything else, with weight decay 0.1, cosine decay, and 2,000 warm-up steps.
- **Batch:** global batch size of 1,024 windows (2.1M tokens), with a window size of 2,048 tokens.
- **Objective:** cVAE: reconstruction + β·KL, with β = 2e-4 / 3e-4 / 6e-4 for 200M / 1B / 3B, ramped linearly over the first 20k steps.
- **Hardware:** each run uses a single node of 8 × H100 (80 GB); the 3B backbone trains in fp8.

**Fig. 11.** Training Theta-200M, 1B, and 3B

Training reconstruction loss (running median, log scale). Switch the x-axis to compare by steps, tokens, wall-clock time on one 8×H100 node, or compute.

| | Theta-200M | Theta-1B | Theta-3B |
|---|---|---|---|
| Parameters (N) | 0.20B | 0.91B | 3.17B |
| Training tokens (D) | 170B | 170B | 170B |
| Tokens per parameter (D/N) | 839 | 184 | 53 |
| Training precision | bf16 | bf16 | fp8 |
| Wall-clock (8 × H100) | 1 d 7 h | 4 d 11 h | 9 d 11 h |
| GPU-hours | 248 | 856 | 1,819 |
| Compute | 2.7×10<sup>20</sup> | 1.1×10<sup>21</sup> | 3.5×10<sup>21</sup> |
| Throughput per GPU | 303 TFLOP/s | 362 TFLOP/s | 542 TFLOP/s |
| Final training loss | 0.328 | 0.236 | 0.165 |

**Why we plot training curves.** Theta trains in the *infinite-data regime*: 170B tokens is about one pass over the collection, so almost every window is new when the model sees it. Its training loss therefore behaves like a held-out loss. It is also logged every 50 steps and is much less noisy than our periodic validation runs.

## Results

Evaluation in weight space learning is still fragmented, with almost every paper using its own models, tasks, and metrics [10]. We therefore evaluate Theta on standard, publicly available networks (torchvision and timm ImageNet classifiers, unseen networks from our own CIFAR model zoos, and a small GPT-2 language model) and report what each experiment measures alongside the result. We release our model zoos on [Hugging Face](https://huggingface.co/collections/weightspacelabs/eval-model-zoos), so that every result can be reproduced.

### 5.1 Embedding models

Theta's encoder turns any network into latent embeddings, one per weight token. Their mean is a single vector per model: a compact fingerprint that can be compared, searched, and clustered, whatever the architecture. Here we map the whole training collection.

We embed **every one of the 50,000 training models** with Theta-1B, one pooled 128-d vector per model, and project them to 2D with t-SNE [51]. No labels are used for either the embedding or the projection. It is a first, coarse version of the model atlas that Horwitz et al. call for [30], drawn from the weights alone.

**Fig. 12.** Every training model, in Theta's latent space

One dot per model: the mean of its Theta latents, projected to 2D with t-SNE. Switch the color to see what the space organizes by. Click a legend entry to highlight it; hover over a dot for its domain, model family, and size.

Setup

- **Models:** every model of Theta's training collection, 50,000 in all (text 24,653, vision 19,308, audio 4,043, multimodal 245, tabular 13, untyped 1,738). The domain comes from each model's Hugging Face metadata, which is finer than the four curation sub-collections of [Fig. 6](https://weightspacelabs.ai/theta#mix-chart).
- **One vector per model:** the mean of its 128-d latents. The baseline without Theta, used for the raw-token numbers in the text, is the mean of the model's raw 256-weight tokens.
- **Map:** t-SNE (cosine distance) of the 128-d vectors. No labels are used.
- **Colors:** the domain; the seven most common model families (all others, including models without a family, as “other”); or the parameter count on a log scale from 20M to 3.1B.
- **Nearest neighbor:** every model is a query; its nearest other model (exact search on the 128-d or 256-d vectors, not on the 2D map) is a hit if it has the same label. Labels: the domain (six values; chance about 40%) and the model family, i.e., the Hugging Face config `model_type` (about 1,800 values; chance below 1%).

**Without labels, the latent space sorts the collection by what the models do.** A model's nearest neighbor (in terms of cosine distance) in Theta-3B's latent space shares its domain **94.3%** of the time and its model family **90.9%** (the smaller Thetas are slightly lower: 94.0% and 93.7% for the domain with the 1B and the 200M), against **89.5%** and **86.0%** for the mean of its **raw weight tokens**. Chance is about 40% for the domain and below 1% for the model family, one of about 1,800. The raw tokens already score high because fine-tunes of the same base model sit next to each other in any space; Theta's latent space adds a few points on top without being trained for that, while also compressing the model further, which suggests that the learned space is useful.

### 5.2 Reconstruction

Can a model survive a round trip through Theta? We slice a trained neural network into 2,048-token windows, encode every window, decode it back with no text description (i.e., unconditionally), and evaluate the decoded network as it is, on the original network's test set. The latents represent a 2× compression of the weights. For networks with BatchNorm we recompute the BatchNorm statistics on a few unlabeled batches. Without this step, small weight errors shift the activation statistics and accuracy collapses to chance, even when the weights themselves are reconstructed closely.

We evaluate six trained networks with three architectures. Three come from model zoos we trained and collected ourselves: a ResNet-18 and a ViT-S on CIFAR-10, and a ResNet-18 on CIFAR-100. These zoos are not part of Theta's training collection, so Theta has never seen these networks; we mark them “unseen”. The other three are public ImageNet classifiers: a ResNet-18, a ResNet-50, and a ViT-S (torchvision and timm weights), which may well be in the training collection. Theta should reconstruct seen and unseen networks about equally well: it trains in the infinite-data regime and sees each model about once (see [training details](https://weightspacelabs.ai/theta#train-details)), so it cannot memorize individual models, and its training loss tracks the held-out loss. We compare Theta-200M, Theta-1B, and Theta-3B, all at the end of training (80k steps). All three are cVAEs, as our default setting.

**Fig. 13.** Larger Theta, better reconstructions, and ten refinement steps

Top-1 accuracy of the decoded network from the encoder latents (ring) and after 10 refinement steps (dot). Black tick: the original. Last row: next-token loss of a small GPT-2, where lower is better.

Setup

- **Theta:** Theta-200M, Theta-1B, and Theta-3B, all cVAEs at the end of training (80k steps).
- **Networks:** a ResNet-18 and a ViT-S on CIFAR-10 and a ResNet-18 on CIFAR-100 from our own model zoos, which Theta has never seen (“unseen”); public ImageNet ResNet-18, ResNet-50, and ViT-S (torchvision and timm weights); a small GPT-2-style model (6 layers, width 128, 7.75M parameters) on LM1B.
- **Reconstruction (ring):** the network is sliced into 2,048-token windows (`state_dict` order), every window is encoded and decoded with no text description, and the decoded network is evaluated as it is on the original network's test set; networks with BatchNorm get their statistics recomputed on a few unlabeled batches.
- **Refinement (dot):** 10 steps of Adam on the latents through the frozen decoder (learning rate 0.05, constant), matching the original weights only; no training data. The column on the right lists the result after refinement.
- **GPT-2 checkpoint:** trained by us on LM1B in NiNo's language-model setup [52], but with Muon (Muon rate 0.01 for the weight matrices, 0.0002 for the other parameters), a constant schedule, and batch size 32. It scores 4.75 on the LM1B test file.
- **GPT-2 row:** next-token loss on its own axis, so refinement moves the dots to the left; dashed line: the loss of a uniform guess over the vocabulary.
- **Evaluation:** single runs; ImageNet on a validation set.

Data table

| network | original | Theta-200M: encoder → 10 steps | Theta-1B: encoder → 10 steps | Theta-3B: encoder → 10 steps |
|---|---|---|---|---|
| ResNet-18, CIFAR-10 (unseen) (top-1, %) | 86.3 | 79.0 → 80.6 | 82.0 → 82.7 | 83.0 → 84.4 |
| ResNet-18, CIFAR-100 (unseen) (top-1, %) | 69.6 | 59.1 → 63.2 | 58.2 → 65.9 | 60.3 → 65.4 |
| ViT-S, CIFAR-10 (unseen) (top-1, %) | 85.1 | 39.2 → 60.9 | 64.1 → 74.7 | 73.3 → 81.8 |
| ResNet-18, ImageNet (top-1, %) | 69.7 | 34.0 → 42.6 | 45.8 → 54.1 | 52.3 → 62.4 |
| ResNet-50, ImageNet (top-1, %) | 76.3 | 16.2 → 19.9 | 35.8 → 52.7 | 60.4 → 67.4 |
| ViT-S, ImageNet (top-1, %) | 79.4 | 0.1 → 0.1 | 0.3 → 0.6 | 0.8 → 30.6 |
| GPT-2, 6 layers × 128, LM1B (next-token loss, lower is better) | 4.75 | 7.69 → 6.28 | 7.55 → 6.21 | 6.49 → 5.75 |

**A larger Theta reconstructs better.** From the encoder latents alone (rings), the decoded networks reach **37.9% → 47.7% → 55.0%** top-1 on average with Theta-200M, 1B, and 3B, against 77.7% for the originals. Accuracy rises with size on 5 of the 6 networks. The gain is largest on ImageNet ResNet-50: 16.2% → 35.8% → 60.4% top-1 (original 76.3%). ImageNet ViT-S is not recovered from the encoder latents by any size, but refinement, discussed next, changes that.

### 5.3 Latent refinement

The encoder's latents are a starting point, not the final result. Theta's decoder is differentiable, so we can optimize the latents of a single network until the decoded weights match the original weights more closely. We run Adam on the latents through the *frozen* decoder to minimize the reconstruction loss between the input and output networks (the squared weight error, normalized per window). Ten optimization steps already give a large part of the gain, so 10 steps is the default in the experiments that follow; below we also show how far 50 and 200 steps go. This **latent refinement** uses only the original weights: no data from the original model's training, and Theta's parameters stay frozen. As before, ResNets get their BatchNorm statistics re-estimated on 512 unlabeled images.

The dots in [Fig. 13](https://weightspacelabs.ai/theta#refine-chart) show the result of 10 steps.

**Ten steps recover much of the accuracy, and a larger Theta recovers more.** With Theta-3B, ImageNet ResNet-50 goes from 60.4% to **67.4%** top-1 after 10 steps (original 76.3%). Averaged over the 6 networks, 10 steps reach **44.6% → 55.1% → 65.3%** top-1 for Theta-200M, 1B, and 3B (originals 77.7%). ImageNet ViT-S shows the biggest effect of size: it stays out of reach for the 200M (0.1%) and the 1B (0.6%), while the 3B brings it to **30.6%** in 10 steps. A larger Theta needs fewer steps ([Fig. 14](https://weightspacelabs.ai/theta#steps-chart)).

**Theta generalizes to other domains, too.** The same refinement works on a small GPT-2-style language model (6 layers, width 128, 7.75M parameters) that we trained on the LM1B corpus following the language-model setup of NiNo [52], but with Muon [37] (last row of [Fig. 13](https://weightspacelabs.ai/theta#refine-chart)). Ten refinement steps bring its next-token loss from 6.5–7.7 with the encoder latents to 5.8–6.3, toward the original 4.75; a uniform guess over the vocabulary scores 10.8. Here too the larger Theta is better, most clearly the 3B. Beyond vision and language, Theta can also reconstruct many models well in terms of R², but we leave a comprehensive analysis of other domains to future studies.

**Fig. 14.** More steps, closer to the original

Against the number of refinement steps (0 = encoder latents; square-root scale). Left: top-1 accuracy averaged over the six vision networks above. Right: next-token loss of the small GPT-2, where lower is better. Dashed curve: Theta-200M trained four times as long (320k steps), with about the training compute of Theta-1B. Dashed lines: the original networks.

**Model size (N) or training tokens (D)?** The dashed curves are a Theta-200M trained four times as long (320k steps, about 670B tokens). This run used 1.08×10<sup>21</sup> FLOPs, about as much as Theta-1B (1.11×10<sup>21</sup>; see the table under [Fig. 11](https://weightspacelabs.ai/theta#train-chart)). This longer run is better than the 80k-step 200M at every step count (52.3% against 44.6% after 10 steps), but stays below the 1B (55.1%) at about the same compute, and on the small GPT-2 it is slightly worse than the 80k-step 200M (loss 6.58 against 6.28 after 10 steps). **At equal compute, the budget is better spent on a larger Theta than on more tokens**, in line with the scaling laws of language models [33, 34]. All our runs see many more tokens per parameter (D/N of 53 for Theta-3B, 184 for Theta-1B, 839 for Theta-200M, and 3,355 for the longer run) than the roughly 20 that Chinchilla found compute-optimal for language models. This further suggests that Theta should be scaled up more in model size (N) than in token count (D).

### 5.4 Latent optimization

Refinement optimizes latents to match known weights. We can also optimize them for a task: train a network by running Adam on Theta's latents of that network instead of on its weights, with the task's own loss. The weights are `w = w0 + dec(z) − dec(z0)` with `z0 = enc(w0)`, so training starts exactly at the usual random initialization `w0`. Theta stays frozen, and it was never trained to optimize anything. For the small CNN of [Fig. 15](https://weightspacelabs.ai/theta#teaser-fig) we add a shell constraint, inspired by WeightCLIP [28]: every latent token is held at the norm of Theta's prior (√128 ≈ 11.3) for the first 1,500 steps, after which the decoder reads tokens rescaled to that norm. [Fig. 16](https://weightspacelabs.ai/theta#lopt-chart) reports plain latent optimization for every Theta (without the shell constraint). The CNN's 126 tokens form one window, without padding. For reference, NiNo [52], a learned trajectory nowcaster trained for this kind of task, reaches the same target on the same CIFAR-10 CNN in 3,542 steps when we run its published model on our setup (2.2× fewer than Adam at the published rate, 7,934 steps), **while Theta trains it much faster, in just 2,822 steps (2.8×).**

Optimizing in a learned latent space rather than in the raw space has been explored before. LEO meta-learns a low-dimensional latent space from which a classifier's parameters are generated and adapts to new tasks with gradient steps in that space [53]; molecules have been designed by searching the continuous latent space of a variational autoencoder [54]; and functa represent each signal by a small latent modulation of a shared network, fitted by gradient descent [55]. Unlike LEO, **Theta was never trained to adapt or to optimize**: its latent space comes from reconstructing 50,000 networks, and latent optimization uses it as it is.

**Fig. 15.** Training in Theta's latent space vs. writing the weights by an LLM

The same small CNN on CIFAR-10, from the same random initialization. Squares: the 16 filters of its first conv layer (3×3 pixels, RGB; mid-gray = 0). Adam on the weights; weight-space programming [4], where an LLM agent (here Claude Opus 5.5) writes every weight itself; and Adam on Theta's latents, decoded by the frozen Theta-200M, which was never trained to optimize anything. Over 10 seeds, the latent run reaches 66% test accuracy in 2.8× fewer steps than Adam (median 2,822 against 7,934). Hover over the chart to scrub; details under Setup.

Setup

- **Network and task:** a CNN with three 3×3 conv layers (16, 32, 32 channels, ReLU), global average pooling, and a linear classifier, 14,666 weights; CIFAR-10, the C10-16 task of NiNo [52].
- **Metric:** the first training step at which test accuracy reaches 66% (NiNo's target), median over 10 fresh random initializations (seeds 2000–2009); the chart shows seed 2005, the seed closest to both medians, as the best test accuracy so far.
- **Adam on the weights:** learning rate 0.003 (following the NiNo setup), batch size 128, 10,000 steps.
- **Adam on Theta's latents:** the frozen Theta-200M decodes the weights, `w = w0 + dec(z) − dec(z0)` with `z0 = enc(w0)`, so training starts at the same initialization; 126 latent tokens of 128 numbers in one unpadded window, learning rate 0.03, with the shell constraint: every token held at the norm of Theta's prior (√128 ≈ 11.3) for the first 1,500 steps, after which only the decoder's input is rescaled to that norm. Same mini-batches and loss.
- **Weight-space programming** [4]: an LLM agent (Claude Opus 5.5, run in Claude Code) writes every weight itself, with no optimizer and no gradients, from formulas and class averages over 5,000 practice images; six recorded versions, drawn one per 2,000 steps.
- **Colors:** mid-gray = 0, full range ±2.81 for the two trained networks and ±0.6 for the one written by the LLM, whose weights are much smaller.

Test accuracy, one seed

**What each method costs.** Writing the network by an LLM, as in Weight Space Programming, took the agent 23 model calls and about 38,500 generated tokens, and it plateaued at **31.8% test accuracy**, far from the 66% target. Assuming a frontier model with ~1T active parameters, those calls cost on the order of **10<sup>17</sup>–10<sup>18</sup> FLOPs**. Adam on Theta's latents reaches 66% in a median of 2,822 steps (Adam on the weights: 7,934), under **10<sup>15</sup> FLOPs** including the frozen decoder: hundreds of times less compute, and a better neural network.

**Fig. 16.** Fewer steps to the same accuracy

Steps to reach the same test accuracy (median of 10 seeds) and the speedup over Adam on the weights: on the CNN over Adam at the published rate (NiNo's setup), on the other tasks over tuned Adam. Bars are scaled per task to the slowest run.

Setup

- **Tasks:** the CIFAR-10 CNN above (14,666 weights; target 66% test accuracy within 10,000 steps, the C10-16 task of NiNo [52]); a tiny ViT on CIFAR-10 (patch 4, width 64, 3 blocks, 4 heads, 108,554 weights; target 64.8% test accuracy, the final level of Adam at a constant rate of 0.001 after 4,000 steps); and a small MLP on the Higgs tabular task (target: the test accuracy that Adam at its best constant rate reaches at the end of a 3,000-step budget).
- **Metric:** the first step at which test accuracy reaches the target, median over 10 fresh random initializations (seeds 2000–2009). Speedup = the reference Adam's steps divided by the run's steps: on the CNN the reference is Adam at the published rate, as in NiNo; on the other tasks it is the tuned Adam.
- **Adam on the weights** (batch size 128): CNN at the published rate 0.003 (7,934 steps) and at the tuned rate 0.006 (5,804), both constant; tiny ViT 0.005 with a cosine decay and 800 warm-up steps (3,060); Higgs MLP 0.006 with a cosine decay (1,730). Tuned on separate seeds.
- **Random decoder** (latent baseline): Theta's decoder replaced by one fixed random 128 × 256 matrix shared by every token, `w = w0 + z R`, everything else as for plain latent optimization; one setting per task (CNN constant rate 0.006, ViT 0.003 with a cosine decay and 400 warm-up steps, Higgs with a cosine decay).
- **Adam on Theta's latents:** each Theta frozen; `w = w0 + dec(z) − dec(z0)`, so training starts at the same initialization; one unpadded window. Plain latent optimization for every bar, with the rate and the schedule of each Theta tuned per task on separate seeds. The tick and asterisk on the Theta-200M bar of the CNN mark the run with the shell constraint (tokens held at the norm of Theta's prior for the first 1,500 steps, then only the decoder's input is rescaled), the setting of [Fig. 15](https://weightspacelabs.ai/theta#teaser-fig).
- **Steps, not time:** a latent step costs 4–6× an Adam step with Theta-200M, 10–15× with the 1B, and about 40× with the 3B.

On the small CIFAR-10 CNN above, plain latent optimization (without the shell constraint) with Theta-200M reaches 66% test accuracy in 3,534 steps, 2.2× fewer than Adam; the shell constraint brings it to **2.8×** ([Fig. 15](https://weightspacelabs.ai/theta#teaser-fig)). Theta-3B is close behind (2.1×). The gains do not yet grow uniformly with Theta's size, but **the largest Theta is the fastest on the other two tasks.** On a tiny ViT trained on CIFAR-10 (109k weights) and on the Higgs MLP, Theta-3B needs **1.2× fewer** steps than tuned Adam. **The trained decoder is what helps:** latent optimization with Theta's decoder replaced by one fixed random linear map, with everything else the same, is level with tuned Adam on the CNN (5,656 steps) and slower than it on the ViT (3,230) and Higgs (2,070).

### 5.5 A smoother latent space with the KL term

Theta is trained as a variational autoencoder, as is D2NWG [56], one of several methods that encode network weights into a latent space [12, 57, 17]: besides reconstructing the weights, a KL term pulls its latent embeddings toward a Gaussian prior. Does that make the latent space better behaved? We perturb the embeddings `z` of a trained ImageNet ResNet-18 and watch how quickly the decoded network breaks, for Theta-3B trained with and without the KL term (everything else equal). We mix the embeddings with Gaussian noise, `z_a = (1 − a)·z + a·σ·ε`, where `σ` is the typical size of each model's own latents (0.95 with the KL term, 1.68 without), so that every noise level `a` means the same noise-to-signal ratio for both. We decode the first window of the network, its first 41 tensors (from `conv1` to `layer2.1.conv1`), keep the rest as it is, and measure ImageNet top-1.

**Fig. 17.** The KL term makes the latent space more robust

First-layer filters of an ImageNet ResNet-18 decoded by Theta-3B with and without the KL term, as the noise level `a` falls from 0.4 to 0. Below: ImageNet top-1. Hover over the chart to scrub.

Setup

- **Theta:** Theta-3B with and without the KL term, both at 80k steps; the KL term is the only difference.
- **Noise:** `z_a = (1 − a)·z + a·σ·ε`, with `σ` the root mean square of each model's own latents (0.95 with the KL term, 1.68 without), so every level `a` is the same noise-to-signal ratio for both; one noise sample per level, 21 levels.
- **Decoded part:** the first window of the network, its first 41 tensors (`conv1` to `layer2.1.conv1`); the rest of the network is kept as it is.
- **Filters:** the 64 first-layer filters (7×7, RGB), each on its own color scale.
- **Evaluation:** ImageNet top-1 on a validation set; original network 69.7%.

At `a = 0.4` both decoded networks are at chance. As the noise falls, the network decoded by Theta-3B recovers much earlier: at `a = 0.3` it is at 9.3% against 2.2% without the KL term, at `a = 0.2` at 46.8% against 29.2%, and at `a = 0.1` at 62.8% against 57.5%. Without noise the two are close (66.2% against 64.2%; original 69.7%). The KL term costs nothing in reconstruction here, and it widens the region around a network's embedding that still decodes to a working network. That smoothness is what latent refinement and latent optimization rely on, since both move a network through the latent space. **The KL term helps latent optimization too.** On the CIFAR-10 CNN of [Fig. 16](https://weightspacelabs.ai/theta#lopt-chart), with plain latent optimization and the learning rate tuned for each, Theta-3B reaches the target in 3,766 steps, against 4,456 without the KL term (2.1× against 1.8× fewer steps than Adam).

## Conclusion

**Fig. 18.** Theta-3B achieves better performance on most tasks

Language models went from GPT-1 [5], a pretrained model that hinted at what transfer could do, to GPT-4 [58] in a few years, by scaling pretraining and then learning to post-train it. Theta is a first step of that kind for weight space: one model, pretrained on 50,000 networks without labels, whose latent space already supports embedding networks, refining them, as well as training new ones faster, none of which it was trained for.

We see immense potential in further scaling and post-training Theta for specific prompts: generating a model for a given dataset, optimizing and nowcasting training runs, distilling a large model into a small or specialized one on the fly, and fingerprinting models across a hub. The models are on [Hugging Face](https://huggingface.co/collections/weightspacelabs/theta?utm_source=theta-blog&utm_medium=release-post&utm_campaign=theta-release) and the code examples on [GitHub](https://github.com/weightspacelabs/theta?utm_source=theta-blog&utm_medium=release-post&utm_campaign=theta-release); we look forward to what the community builds with them.

### Acknowledgements

We are very thankful to our compute partners Lyceum, DCAI, and Nebius, to NVIDIA for the support in the Inception Program, to Google for the support in the Startups Cloud Program, and to Hugging Face for hosting the models this work learns from. We thank other team members David Bucher, Martin Eigenmann, and Iman Zeraatcar for their work behind the scenes and helpful feedback. We are also very thankful to [SPRIND](https://www.sprind.org/) for funding Weight Space Labs through their [Next Frontier AI Challenge](https://www.sprind.org/en/actions/challenges/next-frontier-ai).

## Citation

Please cite this work as:

```
Boris Knyazev, Urban Lutz, Damian Falk, David Jin, Aron Asefaw, Léo Meynent, Moritz Grävinghoff, Tobias Ettling, Konstantinos Tzevelekakis, Rico Städeli, Damian Borth, "Theta: A Foundation Model of Neural Networks",
Weight Space Labs: Blog, December 8, 2026.
```

Or use the BibTeX citation:

```
@article{wsl2026theta,
  author = {Knyazev, Boris and Lutz, Urban and Falk, Damian and Jin, David and Asefaw, Aron and Meynent, Léo and Grävinghoff, Moritz and Ettling, Tobias and Tzevelekakis, Konstantinos and Städeli, Rico and Borth, Damian},
  title = {Theta: A Foundation Model of Neural Networks},
  journal = {Weight Space Labs: Blog},
  year = {2026},
  note = {https://weightspacelabs.ai/theta/}
}
```

## Notes

1. **A rough cost estimate.** The released Weight Space Programming logs [6] record 355,201 input tokens for the single-turn repair of the 171,664-weight car policy, about 2.1 tokens per weight. In the Qwen3.5-0.8B editing experiment, one conversation (the 50-forward-pass budget, one of four) accumulated 1.51M input tokens, 97% of them cached. At 2 tokens per weight, reading all 0.8B weights of that model would take ≈1.7B tokens. Astra's size is not public; *assuming* ~1T active parameters, that is ≈ 2 · 10<sup>12</sup> · 1.7 · 10<sup>9</sup> ≈ 3 · 10<sup>21</sup> FLOPs. Fine-tuning the same model on 1B tokens costs ≈ 6 · 0.8 · 10<sup>9</sup> · 10<sup>9</sup> ≈ 5 · 10<sup>18</sup> FLOPs, roughly 1,000× less. Encoding the whole model with Theta-3B's encoder (3.1M tokens of 256 weights) costs ≈ 10<sup>16</sup> FLOPs, under a minute on one H100.
2. Token count = total weights / 256. Using the mean number of parameters per model in each domain: (20k text × 701M + 15k vision × 1.21B + 5k VLM × 837M + 10k other × 640M) / 256 ≈ 42.8T / 256 ≈ 167B tokens.
3. Compute is estimated analytically as training FLOPs per token × training tokens *D*, with two terms per token: 6*N* for the dense layers (6 FLOPs per parameter; *N* = 12·*d*²·*L*, the transformer blocks), plus 12·*w*·*d*·*L* for the attention (the query–key scores and the weighted sum of values, 4·*w*·*d* per layer in the forward pass, ×3 for training). Here *w* = 2,048 is the window length in tokens, *d* the hidden size, and *L* the number of layers (encoder + decoder).
4. For reference, GPT-2 1.5B (2019) [31] is estimated to have used 1.9 × 10<sup>21</sup> FLOPs for training, assuming about 210B training tokens (20 passes over the roughly 11B tokens of its WebText dataset) [63].
5. Throughput per GPU = training FLOPs per step (2.1M tokens × FLOPs per token, as for Compute) ÷ the average wall-clock time per step ÷ 8 GPUs. The wall-clock time includes data loading, validation, and checkpointing, and the FLOP count covers only the transformer blocks, so this is a lower bound on what the GPUs compute.
6. **Related work.** Fitting a latent code to one given example by gradient descent is a standard tool for generative models of images and shapes. GAN inversion searches the latent space of a pretrained generator for the code that reproduces a photograph [59]; generative latent optimization learns such per-example codes together with the generator [60]; DeepSDF's auto-decoder recovers a 3D shape by optimizing its latent code with the decoder fixed [61]; and Deep Image Prior goes one step further and fits the weights of a randomly initialized generator to a single image [62]. Latent refinement brings the first idea to neural network weights: the example is a trained network, and the generator is Theta's frozen decoder.
7. **Reconstructing all 50,000 training models.** We also encode and decode every model of the training collection and measure how close the decoded weights are to the originals (R² per model). With Theta-3B, the median model is reconstructed with R² 0.87, and 80% of the models lie between 0.68 and 0.95. Vision is the easiest domain (0.91), followed by text and audio (0.86). The smaller Thetas are somewhat worse (median R² 0.80 with the 1B and 0.70 with the 200M), and text gains the most from size. 682 models fall below zero with the 3B, mostly time-series models (TimesFM) and Florence-2 models.
8. **Cost of the network written by an LLM.** Measured from the agent's session log: 23 model calls and ~38.5k output tokens (reasoning, code, and messages), of which ~31.6k went into writing the weights, plus 9 forward-pass runs on a laptop CPU and no gradient steps. Run on its own, the task would read roughly 0.5–1M input tokens. At ~1T active parameters (an *assumption*, as for Astra), 2 · 10<sup>12</sup> FLOPs per token over 0.05–1M processed tokens gives ≈ 10<sup>17</sup>–2 · 10<sup>18</sup> FLOPs. Adam on Theta's latents: per step, a forward and backward pass of Theta-200M's decoder (~10<sup>8</sup> parameters) over the CNN's 126 tokens, ≈ 6 · 10<sup>8</sup> · 126 ≈ 8 · 10<sup>10</sup> FLOPs, plus the CNN's own mini-batch (~3 · 10<sup>9</sup>). Over 2,822 steps that is ≈ 2 · 10<sup>14</sup> FLOPs. Adam on the weights alone needs ≈ 2 · 10<sup>13</sup> FLOPs to reach 66%. For comparison, GPT-6 Astra used 20–29k output tokens per MinAtar policy it wrote from scratch [6].

## References

1. X. Han, Z. Wang, B. Zhao, B. Zhang, J. Li, D. Borth, R. Yu, H. Maron, Y. Ye, L. Yin, F. Neri. A Survey of Weight Space Learning: Understanding, Representation, and Generation. arXiv:2603.10090, 2026. [arxiv.org/abs/2603.10090](https://arxiv.org/abs/2603.10090)
2. R. Rombach, A. Blattmann, D. Lorenz, P. Esser, B. Ommer. High-Resolution Image Synthesis with Latent Diffusion Models. CVPR 2022. [arxiv.org/abs/2112.10752](https://arxiv.org/abs/2112.10752)
3. Black Forest Labs. FLUX. 2024. [github.com/black-forest-labs/flux](https://github.com/black-forest-labs/flux)
4. R. Takehi, J. Teoh, A. Zhang, O. Khattab. Sparks of Weight-Space Programming: LLMs can natively read & write neural network weights. Blog post, Nov 2026. [rikiyat.github.io/blog/weight-space-programming/](https://rikiyat.github.io/blog/weight-space-programming/)
5. A. Radford, K. Narasimhan, T. Salimans, I. Sutskever. Improving Language Understanding by Generative Pre-Training. OpenAI, 2018. [cdn.openai.com/research-covers/language-unsupervised/language_understanding_paper.pdf](https://cdn.openai.com/research-covers/language-unsupervised/language_understanding_paper.pdf)
6. R. Takehi, J. Teoh, A. Zhang, O. Khattab. Weight-Space Programming: experiment logs (lm_understand-logs). GitHub, Oct 2026. [github.com/RikiyaT/lm_understand-logs](https://github.com/RikiyaT/lm_understand-logs)
7. K. Schürholt, G. Bouritsas, E. Horwitz, D. Lim, Y. Gelberg, B. Zhao, A. Zhou, D. Borth, S. Jegelka (organizers). Workshop on Weight Space Learning: Neural Network Weights as a New Data Modality. ICLR 2025 Workshop. [weight-space-learning.github.io/](https://weight-space-learning.github.io/)
8. Y. Ioannou, B. Knyazev, E. Lobacheva, A. Mohammed, A. Orvieto, A. Theus (organizers). Workshop on Weight-Space Symmetries: from Foundations to Practical Applications. ICML 2026 Workshop. [www.weightsymmetry.com/](https://www.weightsymmetry.com/)
9. A. Hopkins, G. Bouritsas, K. Pal, B. Zhao, A. Dravid, F. Frasca (organizers). Workshop on Neural Network Artifacts as a New Data Modality. NeurIPS 2026 Workshop. [artifactsasdata.org/](https://artifactsasdata.org/)
10. T. Ettling, D. Falk, A. Asefaw, L. Meynent, K. Tzevelekakis, Z. Wang, K. Wang, B. Knyazev, H. Maron, D. Borth. Weight Space Learning needs to unify benchmarking! A taxonomy of evaluation practices. NeurIPS 2026 (Position Paper Track). [openreview.net/pdf?id=r2QmG8OjJ9](https://openreview.net/pdf?id=r2QmG8OjJ9)
11. T. Unterthiner, D. Keysers, S. Gelly, O. Bousquet, I. Tolstikhin. Predicting Neural Network Accuracy from Weights. arXiv:2002.11448, 2020. [arxiv.org/abs/2002.11448](https://arxiv.org/abs/2002.11448)
12. K. Schürholt, D. Kostadinov, D. Borth. Self-Supervised Representation Learning on Neural Network Weights for Model Characteristic Prediction. NeurIPS 2021. [arxiv.org/abs/2110.15288](https://arxiv.org/abs/2110.15288)
13. B. Knyazev, M. Drozdzal, G. W. Taylor, A. Romero-Soriano. Parameter Prediction for Unseen Deep Architectures. NeurIPS 2021. [arxiv.org/abs/2110.13100](https://arxiv.org/abs/2110.13100)
14. B. Knyazev, D. Hwang, S. Lacoste-Julien. Can We Scale Transformers to Predict Parameters of Diverse ImageNet Models?. ICML 2023. [arxiv.org/abs/2303.04143](https://arxiv.org/abs/2303.04143)
15. K. Schürholt, B. Knyazev, X. Giró-i-Nieto, D. Borth. Hyper-Representations as Generative Models: Sampling Unseen Neural Network Weights. NeurIPS 2022. [arxiv.org/abs/2209.14733](https://arxiv.org/abs/2209.14733)
16. W. Peebles, I. Radosavovic, T. Brooks, A. A. Efros, J. Malik. Learning to Learn with Generative Models of Neural Network Checkpoints. arXiv:2209.12892, 2022. [arxiv.org/abs/2209.12892](https://arxiv.org/abs/2209.12892)
17. K. Wang, D. Tang, B. Zeng, Y. Yin, Z. Xu, Y. Zhou, Z. Zang, T. Darrell, Z. Liu, Y. You. Neural Network Diffusion. arXiv:2402.13144, 2024. [arxiv.org/abs/2402.13144](https://arxiv.org/abs/2402.13144)
18. A. Navon, A. Shamsian, I. Achituve, E. Fetaya, G. Chechik, H. Maron. Equivariant Architectures for Learning in Deep Weight Spaces. ICML 2023. [arxiv.org/abs/2301.12780](https://arxiv.org/abs/2301.12780)
19. A. Zhou, K. Yang, K. Burns, A. Cardace, Y. Jiang, S. Sokota, J. Z. Kolter, C. Finn. Permutation Equivariant Neural Functionals. NeurIPS 2023. [arxiv.org/abs/2302.14040](https://arxiv.org/abs/2302.14040)
20. M. Kofinas, B. Knyazev, Y. Zhang, Y. Chen, G. J. Burghouts, E. Gavves, C. G. M. Snoek, D. W. Zhang. Graph Neural Networks for Learning Equivariant Representations of Neural Networks. ICLR 2024. [arxiv.org/abs/2403.12143](https://arxiv.org/abs/2403.12143)
21. D. Lim, H. Maron, M. T. Law, J. Lorraine, J. Lucas. Graph Metanetworks for Processing Diverse Neural Architectures. ICLR 2024. [arxiv.org/abs/2312.04501](https://arxiv.org/abs/2312.04501)
22. K. Schürholt, D. Taskiran, B. Knyazev, X. Giró-i-Nieto, D. Borth. Model Zoos: A Dataset of Diverse Populations of Neural Network Models. NeurIPS 2022 Datasets and Benchmarks. [arxiv.org/abs/2209.14764](https://arxiv.org/abs/2209.14764)
23. K. Schürholt, L. Meynent, Y. Zhou, H. Lu, Y. Yang, D. Borth. A Model Zoo on Phase Transitions in Neural Networks. Journal of Data-centric Machine Learning Research (DMLR), 2025. [arxiv.org/abs/2504.18072](https://arxiv.org/abs/2504.18072)
24. E. Horwitz, B. Cavia, J. Kahana, Y. Hoshen. Learning on Model Weights using Tree Experts. CVPR 2025. [arxiv.org/abs/2410.13569](https://arxiv.org/abs/2410.13569)
25. K. Schürholt, M. W. Mahoney, D. Borth. Towards Scalable and Versatile Weight Space Learning. ICML 2024. [arxiv.org/abs/2406.09997](https://arxiv.org/abs/2406.09997)
26. D. Falk, K. Schürholt, D. Borth. The Impact of Model Zoo Size and Composition on Weight Space Learning. ICLR 2025 Workshop on Neural Network Weights as a New Data Modality. [arxiv.org/abs/2504.10141](https://arxiv.org/abs/2504.10141)
27. D. Falk, K. Schürholt, K. Tzevelekakis, L. Meynent, D. Borth. Learning Model Representations Using Publicly Available Model Hubs. arXiv:2510.02096, 2025. [arxiv.org/abs/2510.02096](https://arxiv.org/abs/2510.02096)
28. A. Asefaw, K. Tzevelekakis, D. Falk, L. Meynent, D. Borth. WeightCLIP: Aligning Datasets and Models for Weight Space Learning. ICML 2026. [proceedings.mlr.press/v306/asefaw26a.html](https://proceedings.mlr.press/v306/asefaw26a.html)
29. H. Cheng, B. Zhang, S. Sastry, K. Sreenath. Modeling and Understanding Neural Weights of Humanoid Policies with Diffusion. arXiv:2610.20606, 2026. [humanoid-weight-diffusion.github.io/](https://humanoid-weight-diffusion.github.io/)
30. E. Horwitz, N. Kurer, J. Kahana, L. Amar, Y. Hoshen. We Should Chart an Atlas of All the World's Models. NeurIPS 2025 (Position Paper Track). [arxiv.org/abs/2503.10633](https://arxiv.org/abs/2503.10633)
31. A. Radford, J. Wu, R. Child, D. Luan, D. Amodei, I. Sutskever. Language Models are Unsupervised Multitask Learners. OpenAI, 2019. [cdn.openai.com/better-language-models/language_models_are_unsupervised_multitask_learners.pdf](https://cdn.openai.com/better-language-models/language_models_are_unsupervised_multitask_learners.pdf)
32. T. Brown et al.. Language Models are Few-Shot Learners. NeurIPS 2020. [arxiv.org/abs/2005.14165](https://arxiv.org/abs/2005.14165)
33. J. Kaplan et al.. Scaling Laws for Neural Language Models. arXiv:2001.08361, 2020. [arxiv.org/abs/2001.08361](https://arxiv.org/abs/2001.08361)
34. J. Hoffmann et al.. Training Compute-Optimal Large Language Models. NeurIPS 2022. [arxiv.org/abs/2203.15556](https://arxiv.org/abs/2203.15556)
35. A. Vaswani et al.. Attention Is All You Need. NeurIPS 2017. [arxiv.org/abs/1706.03762](https://arxiv.org/abs/1706.03762)
36. T. Dao, D. Y. Fu, S. Ermon, A. Rudra, C. Ré. FlashAttention: Fast and Memory-Efficient Exact Attention with IO-Awareness. NeurIPS 2022. [arxiv.org/abs/2205.14135](https://arxiv.org/abs/2205.14135)
37. K. Jordan et al.. Muon: An optimizer for hidden layers in neural networks. Blog post, 2024. [kellerjordan.github.io/posts/muon/](https://kellerjordan.github.io/posts/muon/)
38. D. P. Kingma, M. Welling. Auto-Encoding Variational Bayes. ICLR 2014. [arxiv.org/abs/1312.6114](https://arxiv.org/abs/1312.6114)
39. K. He, X. Chen, S. Xie, Y. Li, P. Dollár, R. Girshick. Masked Autoencoders Are Scalable Vision Learners. CVPR 2022. [arxiv.org/abs/2111.06377](https://arxiv.org/abs/2111.06377)
40. A. Dosovitskiy et al.. An Image is Worth 16x16 Words: Transformers for Image Recognition at Scale. ICLR 2021. [arxiv.org/abs/2010.11929](https://arxiv.org/abs/2010.11929)
41. V. Korthikanti et al.. Reducing Activation Recomputation in Large Transformer Models. MLSys 2023. [arxiv.org/abs/2205.05198](https://arxiv.org/abs/2205.05198)
42. R. Hecht-Nielsen. On the algebraic structure of feedforward network weight spaces. Advanced Neural Computers, 1990.
43. S. K. Ainsworth, J. Hayase, S. Srinivasa. Git Re-Basin: Merging Models modulo Permutation Symmetries. ICLR 2023. [arxiv.org/abs/2209.04836](https://arxiv.org/abs/2209.04836)
44. M. Huh, B. Cheung, T. Wang, P. Isola. The Platonic Representation Hypothesis. ICML 2024. [arxiv.org/abs/2405.07987](https://arxiv.org/abs/2405.07987)
45. T. S. Cohen, M. Welling. Group Equivariant Convolutional Networks. ICML 2016. [arxiv.org/abs/1602.07576](https://arxiv.org/abs/1602.07576)
46. J. Brehmer, S. Behrends, P. de Haan, T. Cohen. Does equivariance matter at scale?. Transactions on Machine Learning Research (TMLR), 2025. [arxiv.org/abs/2410.23179](https://arxiv.org/abs/2410.23179)
47. J. Abramson et al.. Accurate structure prediction of biomolecular interactions with AlphaFold 3. Nature 630, 2024. [doi.org/10.1038/s41586-024-07487-w](https://doi.org/10.1038/s41586-024-07487-w)
48. R. Sutton. The Bitter Lesson. Essay, 2019. [www.incompleteideas.net/IncIdeas/BitterLesson.html](http://www.incompleteideas.net/IncIdeas/BitterLesson.html)
49. W. Peebles, S. Xie. Scalable Diffusion Models with Transformers. ICCV 2023. [arxiv.org/abs/2212.09748](https://arxiv.org/abs/2212.09748)
50. J. Ho, T. Salimans. Classifier-Free Diffusion Guidance. arXiv:2207.12598, 2022. [arxiv.org/abs/2207.12598](https://arxiv.org/abs/2207.12598)
51. L. van der Maaten, G. Hinton. Visualizing Data using t-SNE. JMLR 2008. [www.jmlr.org/papers/v9/vandermaaten08a.html](https://www.jmlr.org/papers/v9/vandermaaten08a.html)
52. B. Knyazev, A. Moudgil, G. Lajoie, E. Belilovsky, S. Lacoste-Julien. Accelerating Training with Neuron Interaction and Nowcasting Networks. ICLR 2025. [arxiv.org/abs/2409.04434](https://arxiv.org/abs/2409.04434)
53. A. A. Rusu, D. Rao, J. Sygnowski, O. Vinyals, R. Pascanu, S. Osindero, R. Hadsell. Meta-Learning with Latent Embedding Optimization. ICLR 2019. [arxiv.org/abs/1807.05960](https://arxiv.org/abs/1807.05960)
54. R. Gómez-Bombarelli, J. N. Wei, D. Duvenaud, J. M. Hernández-Lobato, B. Sánchez-Lengeling, D. Sheberla, J. Aguilera-Iparraguirre, T. D. Hirzel, R. P. Adams, A. Aspuru-Guzik. Automatic Chemical Design Using a Data-Driven Continuous Representation of Molecules. ACS Central Science 2018. [arxiv.org/abs/1610.02415](https://arxiv.org/abs/1610.02415)
55. E. Dupont, H. Kim, S. M. A. Eslami, D. Rezende, D. Rosenbaum. From data to functa: Your data point is a function and you can treat it like one. ICML 2022. [arxiv.org/abs/2201.12204](https://arxiv.org/abs/2201.12204)
56. B. Soro, B. Andreis, H. Lee, W. Jeong, S. Chong, F. Hutter, S. J. Hwang. Diffusion-based Neural Network Weights Generation. ICLR 2025. [arxiv.org/abs/2402.18153](https://arxiv.org/abs/2402.18153)
57. S. Huang, X. Yang, H. Lu, X. Wang. Few-shot Implicit Function Generation via Equivariance. CVPR 2025. [arxiv.org/abs/2501.01601](https://arxiv.org/abs/2501.01601)
58. OpenAI. GPT-4 Technical Report. arXiv:2303.08774, 2023. [arxiv.org/abs/2303.08774](https://arxiv.org/abs/2303.08774)
59. R. Abdal, Y. Qin, P. Wonka. Image2StyleGAN: How to Embed Images Into the StyleGAN Latent Space?. ICCV 2019. [arxiv.org/abs/1904.03189](https://arxiv.org/abs/1904.03189)
60. P. Bojanowski, A. Joulin, D. Lopez-Paz, A. Szlam. Optimizing the Latent Space of Generative Networks. ICML 2018. [arxiv.org/abs/1707.05776](https://arxiv.org/abs/1707.05776)
61. J. J. Park, P. Florence, J. Straub, R. Newcombe, S. Lovegrove. DeepSDF: Learning Continuous Signed Distance Functions for Shape Representation. CVPR 2019. [arxiv.org/abs/1901.05103](https://arxiv.org/abs/1901.05103)
62. D. Ulyanov, A. Vedaldi, V. Lempitsky. Deep Image Prior. CVPR 2018. [arxiv.org/abs/1711.10925](https://arxiv.org/abs/1711.10925)
63. Epoch AI. Data on Notable AI Models. epoch.ai, accessed December 2026. [epoch.ai/data/notable-ai-models](https://epoch.ai/data/notable-ai-models)
