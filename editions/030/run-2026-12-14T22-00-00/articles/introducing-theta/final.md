---
source_ids:
- introducing-theta-b5c656f2
content_mode: brief
label: BRIEF
---

We introduce Theta, the first foundation model of neural networks: a 3B-parameter model trained on 50,000 open-weight networks, curated from more than 3.2 million on Hugging Face. It encodes any network into a compact latent embedding and decodes it back into functional weights. Compressed 2×, an ImageNet ResNet-50 reaches 60.4% top-1, and 67.4% after 10 refinement steps in the latent space; the original reaches 76.3%. Moving a small CIFAR-10 CNN through that space trains it to 66% test accuracy in 2.8× fewer steps than Adam on its weights, though each latent step costs more. Theta was never trained for this. We see immense potential in further scaling and post-training it, for tasks such as generating a model for a given dataset.
