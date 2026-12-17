# Compression and Intelligence

Berreta Futura · 2026-11-30 · ARTICLE · Ryan Greene

[Article](https://berreta.franleplant.com/026/compression-and-intelligence/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [Prediction is compression](https://berreta.franleplant.com/026/compression-and-intelligence/#section-prediction-is-compression)
- [Offline: borrow a pretrained model](https://berreta.franleplant.com/026/compression-and-intelligence/#section-offline-borrow-a-pretrained-model)
- [Online: learn from scratch](https://berreta.franleplant.com/026/compression-and-intelligence/#section-online-learn-from-scratch)
- [Generalization](https://berreta.franleplant.com/026/compression-and-intelligence/#section-generalization)
- [Offline intelligence](https://berreta.franleplant.com/026/compression-and-intelligence/#section-offline-intelligence)
- [Online intelligence](https://berreta.franleplant.com/026/compression-and-intelligence/#section-online-intelligence)

Pretraining a language model is compression. Its loss, cross-entropy, is the average number of bits needed to encode the data, so pretraining explicitly optimizes a model to encode sequences in as few bits as possible. Used as compressors, Qwen3 models beat gzip and zstd by a wide margin until the cost of their weights is charged, and then they lose badly. Training a model from scratch on the data itself avoids that cost, because the code is just the area under the loss curve. Done this way, it narrowly beats both. If intelligence is the capacity to generalize, these two regimes give two views of it. Offline, the question is how well final weights predict held-out data, and this tracks benchmarks nearly linearly. Online, the question is how efficiently a learner turns experience into prediction, which is data efficiency. As frontier pretraining approaches the wall of all high-quality data on the internet, increased intelligence must come from closing the data efficiency gap between models and humans.

## Prediction is compression

A model's surprisal, −log₂ p(xₜ | x₍<ₜ₎), is the minimum number of bits needed to encode xₜ for anyone holding the model. Summed over a sequence, it gives the length of the encoded data. Arithmetic coding gets within a couple of bits of this for long sequences. Cross-entropy, the pretraining loss, is that sum averaged.

## Offline: borrow a pretrained model

We encoded three datasets with Qwen3 models and compared the result with gzip (level 9) and zstd (level 19). The unit is bits per byte, and raw text is 8.0.

| Dataset | gzip | zstd | Qwen3-0.6B | Qwen3-4B | Qwen3-14B |
|---|---|---|---|---|---|
| Infini-News 2026 | 3.0250 | 2.4707 | 0.8024 | 0.6557 | **0.5994** |
| Magnifica humanitas | 2.7436 | 2.3806 | 0.7127 | 0.6066 | **0.5599** |
| Finnegans Wake | 3.6821 | 3.2505 | 2.1109 | 1.9629 | **1.8738** |

The first two datasets were published a year after Qwen3's weights, which helps to ensure they aren't already in them. The Wake was published in 1939 and was likely in the training data, yet it is still by far the hardest to predict.

Decoding, however, needs the program as well as the bitstream, and for a language model the program includes the weights. Qwen3-0.6B in FP8 is 600 MB. Under this complete accounting, called a two-part code, the smallest model costs 4,801 bpb on Infini-News, against zstd's 2.4707. Naively treating Infini-News as an i.i.d. sample of a larger corpus, we estimate the weights would be amortized enough to beat zstd at around 2.88 GB.

## Online: learn from scratch

The encoder and decoder initialize identical weights from the same random seed. Each datum is transmitted at the current model's surprisal, and then both sides take the same deterministic training step. The weights are never sent. The cost is the cumulative training loss plus a small constant program. This is prequential coding.

We used a 220M-parameter byte-level model from the slowrun codebase, with the same hyperparameters for every dataset:

| Dataset | gzip | zstd | preq |
|---|---|---|---|
| Infini-News 2026 | 3.0250 | 2.4707 | **2.4221** |
| Magnifica humanitas | 2.7436 | 2.3806 | **2.2811** |
| Finnegans Wake | 3.6821 | 3.2505 | **2.6726** |

The wins are narrow, and most decisive on the Wake. At larger scale, nncp, the leader of the Large Text Compression Benchmark, compresses enwik9 to 0.8531 bpb, against zstd's 1.7254.

The comparison between the two regimes reduces to one asymmetry. Offline pays b|θ|, the cost to store the weights. Online pays R(X), the cumulative regret, which is the cost to learn them. Prequential coding wins when R(X) < b|θ|.

## Generalization

A program with X hard-coded verbatim predicts it perfectly. But each hard-coded symbol costs at least as many program bits as it saves in data bits, so it never shortens the complete description. The only bits that turn a profit are those reused across many predictions. How far the complete description falls below the raw size is therefore evidence that the program captured reusable predictive structure.

Our working definition of generalization is the capacity to reuse learnings from prior experience to accurately model novel data. The distance between prior and novel data has no known information-theoretic measure, so we control for it instead.

There are two ideal limits:

- **Kolmogorov complexity.** This is the ideal offline. It is the length of the shortest program that outputs X, and it is incomputable.
- **Solomonoff induction.** This is the ideal online. It is a mixture over every program, each weighted by 2^−length, and it is never worse than any computable predictor q by more than K(q) + O(1).

The programs that best compress the past dominate the optimal prediction of the future.

## Offline intelligence

Huang et al. (2024) measured thirty-one open-weight models on two things: compression of pretraining-like data sourced after the models' knowledge cutoff, and knowledge and reasoning benchmarks. They found a nearly linear relation. The sizes of the weights were excluded, on the argument that enough data would amortize them.

The outliers tell a different story. Qwen punched well above its compressive weight on math, which the authors say "implies that the Qwen model series may be exposed to the GSM8K training data, MATH training data, and even the MATH test data." Its best-in-class score on the GSM8K train set, beside a run-of-the-mill score on the test set, is a damning exemplar of an inability to generalize. Loss on broad corpora proved harder to game, but from frozen weights we can never in principle be sure how skewed training was. An evaluation of the artifact cannot account for the process that produced it.

## Online intelligence

In this view intelligence is a property of the learner. This is Chollet's skill-acquisition, as opposed to skill.

The prequential codelength charges prior and experience in one measure. Every bit of structure built into the learner is in c, and it only pays if it is reused enough. Chollet would also charge the search that produced the prior. The compression view holds that the learner's codelength is both necessary and sufficient.

On the same X, a shorter code means more predictive value extracted per datum, which is data efficiency. One confounder stays uncharged: the data's inherent difficulty. For that reason, learners must be compared on the same data in the same order.

Neither final loss nor codelength is scale-invariant, and a verdict at one T can flip at a larger one. Fitting the loss as ℓ(t) ≈ H + B·t^−β gives the following codelength:

codelength ≈ HT + (B/(1−β))·T^(1−β) + c

As T → ∞, only the floor H matters. But T is bounded, because frontier datasets are approaching all available high-quality data on the internet. Patel (2026) estimates that humans acquire language and learn to drive from three to six orders of magnitude less experience than models. Where before we could compensate for learning less from each token by training on more tokens, today the limit is set by the data efficiency of the learner.

Figure · [Qwen3 Offline Compression Extrapolation](https://berreta.franleplant.com/026/compression-and-intelligence/#figure-figure-1)

Figure · [Prequential Training Loss Curve](https://berreta.franleplant.com/026/compression-and-intelligence/#figure-figure-2)

Figure · [Comparing Costs](https://berreta.franleplant.com/026/compression-and-intelligence/#figure-figure-3)

## Original sources

- [Compression and Intelligence](https://www.greene.sh/compression-and-intelligence/) · 2026-07-25
