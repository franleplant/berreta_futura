# GPT-6 models design proteins

Berreta Futura · 2026-11-30 · BRIEF · OpenAI

[Article](https://berreta.franleplant.com/024/gpt-6-models-demonstrate-intrinsic-protein-desig/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

Our GPT‑6 models can design new protein shapes and the amino acid sequences that fold into them using only reasoning and code, without calling specialized biology models. We gave GPT‑6.2 five target proteins and marked where a small protein should attach; it wrote code to produce three‑dimensional designs. With our research partner Onava, we tested 322 of the resulting minibinders in the lab, and 35 (10.9%) showed evidence of binding to their intended target. The original RFdiffusion study reported higher hit rates, though rates depend heavily on how strictly designs are filtered first and on how binding is defined.

The model can also write the sequences. Given six small antibodies against IL‑4Rα with their binding loops removed, it designed new loops: of 182 designs tested, 128 (70%) showed signs of binding. We relied on specialized models, SolubleMPNN, ProteinMPNN, Boltz‑2, ESMFold2, to supply sequences and filter candidates, so this doesn't yet establish end‑to‑end design without them. The frontier stays jagged: predicting a whole structure from sequence alone remains hard, averaging 0.38 TM‑score for our latest internal model against 0.93 for ESMFold2. And binding is only one step toward a medicine; specificity, stability, activity and safety would all need establishing.

Next we want minibinders for harder targets, designs that produce a specific biological effect rather than mere attachment, and a wider range of molecules: multi‑target binders, RNA, small molecules including PROTACs. The capabilities that help design medicines could also be misused, and our Preparedness Framework guides how we assess those risks and test safeguards. The goal is for scientists to describe what a molecule should do in plain language.

## Original sources

- [GPT-6 models demonstrate intrinsic protein-design capabilities](https://openai.com/index/gpt-6-models-demonstrate-intrinsic-protein-design-capabilities/) · 2026-11-24
