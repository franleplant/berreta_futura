# Introducing Theta

Berreta Futura · 2026-12-14 · BRIEF · Boris Knyazev, Urban Lutz, Damian Falk, David Jin, Aron Asefaw, Léo Meynent, Moritz Grävinghoff, Tobias Ettling, Konstantinos Tzevelekakis, Rico Städeli, Damian Borth

[Article](https://berreta.franleplant.com/030/introducing-theta/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

We introduce Theta, the first foundation model of neural networks: a 3B-parameter model trained on 50,000 open-weight networks, curated from more than 3.2 million on Hugging Face. It encodes any network into a compact latent embedding and decodes it back into functional weights. Compressed 2×, an ImageNet ResNet-50 reaches 60.4% top-1, and 67.4% after 10 refinement steps in the latent space; the original reaches 76.3%. Moving a small CIFAR-10 CNN through that space trains it to 66% test accuracy in 2.8× fewer steps than Adam on its weights, though each latent step costs more. Theta was never trained for this. We see immense potential in further scaling and post-training it, for tasks such as generating a model for a given dataset.

## Original sources

- [Introducing Theta](https://weightspacelabs.ai/theta) · 2026-12-08
