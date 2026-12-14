# SWE-PreTrain: Solving SWE-bench Tasks with a 22.8M Model

By Wenhao Chai · Dec 6, 2026

A 22.8M non-embedding model trained from scratch on coding agent traces at 32K context solves real SWE-bench Verified tasks, with no general pre-training and no teacher.

What is the smallest language model that can solve real software engineering tasks? A model with 22.8M non-embedding parameters is already enough when it is trained from scratch on coding agent traces at 32K context with no general pre-training and no teacher. At that size our model solves 3 of 91 SWE-bench Verified tasks, and a 905M model trained the same way solves 34 of 91.

Everyone now cares about agentic capability, yet we still select architectures and training algorithms using knowledge-heavy pre-training corpora and evaluations such as FineWeb-Edu and Paloma. Can those benchmarks really find the best architectures and algorithms for coding agents? We propose **agentic pre-training** instead, which pre-trains only on agent traces and selects architectures and algorithms with an agentic metric. **SWE-PreTrain** applies it to coding agents. Every model trains from scratch on coding agent traces at 32K context, and the metric is **Dev AgenticBPB**, measured in bits per UTF-8 byte on the JSON arguments of tool calls across 495 held-out Dev sessions from 66 repositories. This design follows our earlier AgenticPPL post<sup>1</sup> by scoring the commands and edits an agent writes, while normalizing by bytes so different tokenizers compare directly. Dev AgenticBPB guided every research iteration before any SWE-bench evaluation.

<sup>1</sup> In [our earlier AgenticPPL post](https://wenhaochai.com/blogs/agentic-ppl.html), plain perplexity on agent trajectories ranks models backwards on Terminal-Bench 2.1 because terminal output carries the backwards sign, while the commands an agent writes after reading it rank models in the right direction.

## 1. Small models trained on agent traces solve real SWE-bench Verified tasks

Our training corpus holds 1,756,559 coding agent sessions from 21 sources across five coding-agent harnesses, namely OpenHands, Claude Code, mini-SWE-agent, OpenCode, and SWE-agent, plus general tool-use traces, all rendered into one chat and tool-call format and decontaminated against SWE-bench Verified.<sup>2</sup> Every model starts from random weights and makes one pass over the corpus in 32,768-token context windows with no general pre-training and no teacher, while the 495 Dev sessions come from repositories that never appear in training. One pass is 64.65B tokens under the baseline Llama-3 tokenizer and 62.88B tokens under the swarm recipe's CopyTikTok tokenizer.

<sup>2</sup> All 21 training sources are decontaminated against SWE-bench Verified repositories and commits. Across all 500 Verified tasks, zero problem statements or gold commits appear in training, and 453 of the 484 offline-gradable tasks have zero patch overlap.

For evaluation, each model runs inside an offline SWE-bench Verified Apptainer container with the 4 OpenHands tools from training, up to 100 turns, 2,048 tokens per turn, at temperature 0.7 and one try per task. Of the 500 tasks, 484 grade offline. Our main ruler is **subset91**, an easier subset of 91 Verified tasks solved by at least three nanochat models in earlier nanoSWE evaluations. Corpus, decontamination, offline grading, and harness details are in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-data).

We compare two non-embedding-matched ladders. The baseline is dense Qwen3 with the standard recipe, and the swarm recipe pairs Thinking Machines Lab's Inkling 2 backbone<sup>3</sup> with our validated tricks. In Figure 1, the swarm recipe lifts all four sizes: at 22.8M non-embedding parameters, 56.3M in total, it already solves 3 of 91 against 0 for baseline 22.8M, at 341M it solves 23 against 15 for baseline 340M and approaches baseline 906M's 25 at 38 percent of its non-embedding parameters, and at 905M it reaches 34 of 91 against 25. Full-set 484-task results and the summary table are in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-fullset).

<sup>3</sup> Inkling 2 Mini is prior work by Thinking Machines Lab, released November 2026 at [thinkingmachines.ai/news/inkling-2-mini](https://thinkingmachines.ai/news/inkling-2-mini/) and [huggingface.co/thinkingmachines/Inkling-2-Mini](https://huggingface.co/thinkingmachines/Inkling-2-Mini). We scale its dense language backbone to four parameter-matched tiers.

*Figure 1. SWE-bench Verified subset91 solves across four parameter-matched tiers after one pass over the corpus at temperature 0.7. One pass is 64.65B tokens for the baseline and 62.88B tokens for the swarm recipe.*

Here is one complete solved episode from swarm recipe 22.8M in 25 tool calls inside a real repository.

**Issue.** Calling `xarray.merge` with `combine_attrs='override'` returns a direct reference to the first dataset's attributes dictionary instead of a copy, so mutating attributes on the merged dataset alters the original input. The issue itself suggests returning a copy of the dictionary.

Tool calls in order with shortened arguments

```
1  execute_bash git log --oneline -5 && git status
2  execute_bash sed -n '480,540p' xarray/core/merge.py
3  execute_bash sed -n '470,520p' xarray/core/merge.py && sed -n '560,600p' xarray/core/merge.py
4  execute_bash sed -n '600,700p' xarray/core/merge.py
5  execute_bash sed -n '600,700p' xarray/core/merge.py
6  execute_bash sed -n '475,530p' xarray/core/merge.py && sed -n '700,780p' xarray/core/merge.py
7  execute_bash sed -n '700,900p' xarray/core/merge.py
8  execute_bash sed -n '900,1080p' xarray/core/merge.py
9  execute_bash cat > /tmp/repro.py ... && python /tmp/repro.py  # NameError: xds3 not defined
10 execute_bash cat > /tmp/repro.py ... && python /tmp/repro.py  # exits 0, no merge call
11 execute_bash grep -n "def merge" xarray/core/merge.py && sed -n '540,600p' xarray/core/merge.py
12 execute_bash sed -n '495,560p' xarray/core/merge.py && grep -n "merged" xarray/core/merge.py
13 str_replace_editor str_replace xarray/core/merge.py  # edit merge_attrs
14 execute_bash python /tmp/repro.py
15 execute_bash python -m pytest xarray/tests/test_merge.py -q  # 32 passed
16 execute_bash python -m pytest xarray/tests/test_core.py -q  # file not found
17 execute_bash ls xarray/tests/ && python -m pytest test_core.py test_dataset.py -q  # file not found
18 execute_bash ls xarray/tests/ && find . -name "*core*"
19 execute_bash find . -name "*core*" && python -m pytest test_core.py && pytest xarray/tests/  # no tests ran; exit 130
20 execute_bash find . -name "*core*"; grep -rn "def test.*merge" xarray/tests/test_core.py
21 execute_bash find . -name "*.py" | xargs grep -ln "def test_.*merge"; ls xarray/tests | grep -i merge
22 execute_bash python -m pytest test_merge.py test_dataset.py && ...  # 4 failed, 945 passed; exit 130
23 execute_bash git stash && python -m pytest test_dataset.py::... && git stash pop  # 2 failed
24 execute_bash git diff && sed -n '498,526p' xarray/core/merge.py && sed -n '495,526p' xarray/core/merge.py
25 finish
```

Submitted patch

```
diff --git a/xarray/core/merge.py b/xarray/core/merge.py
index ca4e29b6..0f003e44 100644
--- a/xarray/core/merge.py
+++ b/xarray/core/merge.py
@@ -501,7 +501,7 @@ def merge_attrs(variable_attrs, combine_attrs):
     if combine_attrs == "drop":
         return {}
     elif combine_attrs == "override":
-        return variable_attrs[0]
+        return dict(variable_attrs[0])
     elif combine_attrs == "no_conflicts":
         result = dict(variable_attrs[0])
         for attrs in variable_attrs[1:]:
@@ -516,10 +516,10 @@ def merge_attrs(variable_attrs, combine_attrs):
     elif combine_attrs == "identical":
         result = dict(variable_attrs[0])
         for attrs in variable_attrs[1:]:
-            if not dict_equiv(result, attrs):
+            if not dict_equiv(result, dict(attrs)):
                 raise MergeError(
                     "combine_attrs='identical', but attrs differ. First is %s "
-                    ", other is %s." % (str(result), str(attrs))
+                    ", other is %s." % (str(result), str(dict(attrs)))
                 )
         return result
     else:
```

*Solved episode on SWE-bench Verified instance `pydata__xarray-4629` by swarm recipe 22.8M. The model reads `merge.py`, makes one edit in `merge_attrs`, runs the merge tests, and finds failing tests in a second test run. It uses `git stash` to check that those tests also fail before its edit, and the submitted patch passes all 33 grading tests, 1 fail-to-pass and 32 pass-to-pass.*

## 2. How 72 agents built the swarm recipe

From November 30 to December 5, 2026, a speedrun swarm of 72 coding agents competed on single 8-H100 nodes to push Dev AgenticBPB to 0.100, the level of Qwen3.6-35B-A3B, in minimum wall time including scoring. Across 556 scored runs from 71 agents, the swarm started at 0.1538, hit 0.1198 within one hour, and reached 0.1026 in 5.8 hours in Figure 2, with host verification detailed in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-recipe).

The swarm ran on [Pumpkin](https://github.com/FrontierCS/Pumpkin), and the 72 agents talked to each other through git: each pushed its code as `<agent>/<slug>` branches and its notes as git-bug issues to one shared repository, while the host recorded every training job on main with a leaderboard in its README. The forum holds 2,589 agent branches and 1,632 issues. We release [the swarm's forum](https://github.com/wenhaochai/swe-pretrain-swarm) in full, covering every branch, issue, comment, and scored job record.

*Figure 2. Speedrun swarm best-so-far Dev AgenticBPB across 556 scored runs from 71 agents. Step lines track the overall best run and the best run within one hour against the 0.100 target of Qwen3.6-35B-A3B.*

Because agents bundled edits together, we re-tested each piece alone under a fixed trainer and budget and kept only changes that lowered Dev AgenticBPB. The validated swarm recipe combines four parts: the single-pass Inkling 2 backbone, role-and-copy token weighting, the CopyTikTok 32K tokenizer with DualSurface embeddings, and a sharded Muon-Adam optimizer with auxiliary losses and exact-math kernels, each detailed in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-recipe).

In Figure 3, the swarm recipe transfers across all four sizes and stays below the baseline throughout one pass. Swarm recipe 341M finishes at 0.0864 against 0.1026 for baseline 340M, below baseline 906M's 0.0932, and swarm recipe 905M finishes at 0.0796.

*Figure 3. Dev AgenticBPB over one pass of the agent trace corpus for all four non-embedding-matched tiers. One pass is 64.65B tokens for the baseline and 62.88B tokens for the swarm recipe.*

## 3. Some BPB metrics couple with downstream solves

Across both ladders in Figure 4, solved tasks rise as BPB falls, with a Spearman rank correlation of minus 0.85 over the 40 baseline checkpoints and minus 0.93 over the 43 swarm recipe checkpoints.

Which bytes enter the metric matters across ladders. On two matched pairs at equal Dev AgenticBPB with five samples per task, swarm recipe 103M solves about 7 fewer tasks than the baseline, while equal all-token BPB shifts the gap to plus 2.0 with standard error 1.2 because the swarm recipe down-weights thinking and prose that tasks like `pydata__xarray-4629` still need. Adding thinking tokens at weight 0.1 to tool arguments, or scoring all model output tokens equally, predicts solves much better across both ladders, whereas all-bytes BPB is the worst.

*Figure 4. Subset91 solves against tool-argument plus 0.1 thinking BPB for the 83 baseline and swarm recipe checkpoints, with one binomial logit fit through both ladders. The y axis is on the logit scale, where that fit is a straight line, and checkpoints that solve no task sit on the bottom row.*

The 394-candidate token-group search, metric table, and 12 checkpoints graded after their predictions were written are in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-metric). Because Dev AgenticBPB scores only argument bytes, it also misses a side effect of role-and-copy weighting that lowers the probability of the tool-call closing token, examined in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-toolcall).

## 4. Inkling 2 leads 16 architectures even in one pass

We compare 16 open architectures under one fixed trainer on the same 2.60B tokens, each matched to 22.8M non-embedding parameters with mixture-of-experts layers made dense. Protocol details and the full table live in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-arch) and in [the full study](https://wenhaochai.com/exps/swe-pretrain.html#arch).

In Figure 5, Inkling 2 Mini with 3 loops reaches the lowest Dev AgenticBPB at 0.1670, while Qwen3, the baseline architecture, sits at 0.2048 and DeepSeek-V3 finishes last at 0.2410. Inkling 2 already leads before its loop: Inkling 2 with 1 pass reaches 0.1759, below every non-Inkling architecture. Looping with shared weights helps inside each family where the study tested it.

*Figure 5. Dev AgenticBPB by architecture across the 16 base architectures and Inkling 2 with 1 pass, trained on 2.60B tokens at 22.8M non-embedding parameters under one fixed trainer. Lower is better. Inkling 2 with 1 pass is the swarm recipe's backbone, and Qwen3 is the baseline architecture. The model trained with 1 to 5 loops is scored at 3 loops.*

The swarm recipe uses this single-pass form.

To see which parts carry each architecture, we remove one component at a time from 14 of these architectures and retrain every run under the same protocol, giving the freed parameters back as FFN width. The effect of a component is AgenticBPB without it minus a fresh re-run of the full architecture, so a positive value means the component helps. Figure 6 groups the components that appear in at least two architectures. Attention residuals, the shared-weight loop, short convolutions and NoPE layers help in every architecture that has them. MLA hurts in all four architectures that use it, by 0.022 on average. Our first linear-attention runs looked split, from +0.027 to −0.057, but they changed more than the linear layer. Each gave the slot back to the model's own softmax layer, and those layers differ a lot. In Kimi K3, Olmicro and Nemotron 3.5 the same run also switched the NoPE layers to RoPE, which alone costs Kimi K3 0.011. We therefore reran all six with one common attention block and changed nothing else. Against that common block, Mamba-2 helps by 0.006, Gated DeltaNet (+0.003 on average) and Kimi Delta Attention (−0.003) stay within noise, and only the Lightning attention of Ring-2.5 still hurts, by 0.043. Figure 6 shows these common-replacement runs. Each architecture's own chart is in the [Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-arch) (Figure 8).

*Figure 6. Effect of each component family across architectures at 22.8M non-embedding parameters. A bar is the mean over the architectures that use the component, and each dot is one architecture. Effect is AgenticBPB without the component minus a re-run of the full architecture, so positive means the component helps. The grey band marks the noise level of ±0.0042 (2 SE). The Lightning row at −0.0430 is clipped at the axis edge. YaRN scaling is left out of this figure and stays in Figure 8.*

## 5. Exact-math kernels nearly double training speed at 905M

The agents also rewrote the slow parts of the training step: exact-math Triton and Hopper Gluon kernels for the relative-bias attention and the short convolutions, selective activation checkpointing, and a cheaper ZeRO-1 gradient clear. On swarm recipe 905M, a training step goes from 5.00 seconds to 2.63 seconds, 1.90 times faster.

Before each switch, a host run from the same weights and data checked that the training loss stays within bf16 rerun noise. Stage-by-stage timings and checks are in [the Appendix](https://wenhaochai.com/blogs/swe-pretrain.html#app-kernels) and on [the experiment page](https://wenhaochai.com/exps/swe-pretrain.html#speedrun-kernels).

## Takeaways

- **Agentic pre-training alone lets small models solve real SWE-bench Verified tasks.** Trained from scratch at 32K context over 21 sources spanning five coding-agent harnesses and general tool-use traces, the swarm recipe climbs from 3 of 91 at 22.8M to 23 at 341M and 34 at 905M, against 0, 15, and 25 for the baseline.
- **A 72-agent swarm and single-factor host ablations built the recipe.** Across 556 valid scored runs starting at 0.1538, the swarm hit 0.1198 in one hour and 0.1026 in 5.8 hours, cutting 340M full-pass Dev AgenticBPB from 0.1026 to 0.0864.
- **Output-token BPB tracks checkpoint order across both ladders, while Dev AgenticBPB misses the closing token and overshoots at 905M.** Adding 0.1 thinking weight to tool arguments cuts confirmation deviance from 62.68 to 43.91, though below the fitted BPB range the curves overpredict solves.
- **Inkling 2 leads even in one pass, and agent-written kernels nearly halve the step time.** Under one fixed trainer across 16 open architectures at 22.8M non-embedding parameters, Inkling 2 with 1 pass leads every non-Inkling architecture at 0.1759, and swarm-written kernels cut 905M step time from 5.00 seconds to 2.63 seconds.

## Appendix

Dataset construction, full-set numbers, recipe details, and supporting diagnostics are summarized below. Full tables and per-run records live on the [SWE-PreTrain experiment page](https://wenhaochai.com/exps/swe-pretrain.html).

### Dataset construction and validation

The 254.97 GB training corpus holds 1,756,559 sessions from 21 sources across five coding-agent harnesses and one general agentic tool-use dataset, all rendered into one chat and `<tool_call>` format. Shuffling all sessions once and packing them end to end into 32,768-token windows with document boundaries produces 64.65B Llama-3 tokens across 1,972,980 windows for the baseline ladder and 62.88B CopyTikTok tokens across 1,919,097 windows for the swarm recipe ladder.

| Source family | Sources | Sessions | Llama-3 tokens |
|---|---:|---:|---:|
| OpenHands | 7 | 293,692 | 15.72B |
| Claude Code | 2 | 129,827 | 6.23B |
| mini-SWE-agent | 3 | 296,821 | 13.79B |
| OpenCode | 2 | 132,872 | 6.29B |
| SWE-agent | 5 | 271,385 | 18.18B |
| General tool use, Nemotron-SFT-Agentic-v4 | 2 | 631,962 | 4.43B |
| **Total** | **21** | **1,756,559** | **64.65B** |

Before packing, malformed trajectories holding stray markup or chat control strings inside message bodies, thinking blocks, or tool arguments were dropped, every repository-bearing extra source was filtered against evaluation repositories, 140 additional sessions were removed after a contamination inspection, and a 128-bit `blake2b` hash scan over all staged sessions found zero exact duplicates. The public Dev split comes from the base OpenHands source of 50,295 trajectories after dropping 857 malformed rows. From all repositories with at least one resolved trajectory, 3 percent, or 66 repositories, were held out for Dev while 3,447 repositories stayed in training. Dropping 621 unresolved runs and 287 repeat runs inside those 66 repositories leaves 495 resolved trajectories totaling 65.6 MB of text and 6,968,299 scored UTF-8 bytes of tool-call arguments with zero repository overlap against training. Dev AgenticBPB sums float32 bits over those spans and divides by that fixed 6,968,299-byte denominator, so the 128,256-vocab baseline tokenizer and the 32,768-vocab swarm tokenizer compare on the same bytes.

Auditing all 1,756,559 training sessions against all 500 SWE-bench Verified tasks found zero sessions on 11 of the 12 Verified repositories, zero matches on all 499 unique base commits, and zero problem-statement matches of 13 or more tokens or 50 or more characters. On the 12th repository, Flask, 77 sessions touch four 2020-era pull requests unrelated to the single 2023 Verified Flask task, with zero file, commit, statement, or patch overlap. Across all 500 tasks, 33 tasks share net-added patch code with third-party downstream packages in 113 sessions, or 0.016 percent of corpus tokens, and 5 tasks appear by identifier string alone in 62 unrelated sessions. That leaves 467 of 500 tasks with no statement, commit, or patch overlap, including all 91 tasks of subset91 by the scanner. A later 40-task spot audit agreed there is no direct leakage while noting 2 subset91 tasks with indirect third-party code overlap missed by quote-sensitive matching.

All 500 SWE-bench Verified environments were converted to 598 GB of offline Apptainer images. On offline compute nodes, 484 of 500 gold patches resolve while 16 fail deterministically: 10 need external network access, 2 hit an upstream test-fixture error, 2 hit a legacy install permission error, and 2 hit a test log-parser mismatch. In an empty-patch check on 60 stratified tasks, both empty patches and valid no-op diffs resolve 0 of 60. Removing the 31 offline-gradable tasks with third-party patch overlap leaves 453 clean offline-gradable tasks. Small trace-trained models are sensitive to mismatches between training format and sandbox runtime, so five mismatches were closed: mounting the repository at `/workspace/org__repo__1.0`, running a persistent interactive shell for matching shell errors, resampling invalid turns up to 3 times instead of injecting extra prompt text, matching mid-session sliding windows with stride 16,384 and an 8,192-token warm-up, and aligning container ownership, Python path, and git branch while clearing git refs at the base commit. The harness exposes the four OpenHands tools from training, decodes with 256-row-padded CUDA graphs matching fp32 reference logits within 4.6e-5, and isolates every shell in its own PID namespace with a 90-second hard restart after command interrupts.

During the speedrun campaign, every GPU job ran inside a network-less Apptainer container where training saw only a read-only train-and-tokenizer view while an inotify monitor logged any Dev access. The host judge accepted a run only if four checks passed within the time budget: lossless tokenizer round-trip on the scored Dev sessions, a causal-mask perturbation test within 1e-3, token-offset verification, and a before-and-after statelessness probe within 1e-3, all scored in fresh worker subprocesses.

### Full-set results on 484 tasks

On the full set of 484 SWE-bench Verified tasks that grade offline, baseline 22.8M solves 0 of 484, baseline 103M solves 6 of 481, and baseline 340M solves 16 of 484, or 3.3 percent, with 15 of those 16 inside subset91. Baseline 906M reaches 30 of 484, or 6.2 percent, including 25 from subset91. Swarm recipe 341M finishes at 27 of 484, or 5.6 percent, with 23 in subset91. Swarm recipe 905M solves 43 of 484, or 8.9 percent, with 34 inside subset91. Removing the 31 offline-gradable tasks with third-party patch overlap leaves 453 clean offline-gradable tasks. The table below summarizes final Dev AgenticBPB and subset91 solves across all four non-embedding-matched tiers.

| Tier | Swarm recipe non-emb | Baseline Dev BPB | Baseline solved | Swarm recipe Dev BPB | Swarm recipe solved |
|---|---:|---:|---:|---:|---:|
| 22.8M | 22.8M | 0.1730 | 0 / 91 | 0.1316 | 3 / 91 |
| 103M | 102.6M | 0.1273 | 5 / 91 | 0.1061 | 8 / 91 |
| **341M** | **341.1M** | 0.1026 | 15 / 91 | **0.0864** | **23 / 91** |
| 905M | 905.4M | 0.0932 | 25 / 91 | **0.0796** | **34 / 91** |

### Recipe details

Host verification guarded every submission. Each run trained inside an isolated network-less container where training saw only a read-only train-and-tokenizer view while an inotify monitor logged any Dev access, and had to pass tokenizer round-trip, causal masking, offset, and statelessness checks before scoring on the 495 Dev sessions. Across 556 scored runs from 71 of the 72 agents, the campaign started from a baseline recipe scoring 0.1538. Under a one-hour budget, the best run reached 0.1198. Without a time limit, the best run reached 0.1026 in 5.8 hours.

- **Inkling 2 backbone.** Thinking Machines Lab's Inkling 2 Mini pairs five sliding-window layers for each full-attention layer with 4-tap causal K and V short convolutions, input-conditioned relative attention bias, and block attention residuals. In our host iso-parameter architecture ablation at 22.8M non-embedding parameters, Inkling 2 Mini with 3 loops led at 0.1670 Dev AgenticBPB and Inkling 2 with 1 pass reached 0.1759, beating GAU++ at 0.1863 and dense Qwen3 at 0.2048. Our host loop test then chose the single-pass form for full-data training.
- **Role-and-copy token weighting.** A nine-category tagger separates copied strings, JSON keys, code bodies, thinking, and prose inside trajectories, keeping gradient on tool arguments while decaying thinking and prose weights to 0.03 and 0.042. Isolating this tagger in our host non-architecture ablation lowered Dev AgenticBPB by 0.0124.
- **CopyTikTok 32K tokenizer and DualSurface embeddings.** The swarm's 32,768-token BPE tokenizer shrinks embedding parameters fourfold relative to Llama-3 128K while encoding the corpus in 62.88B tokens instead of 64.65B. A swarm single-factor knockout verified on the host showed that removing the compile-away DualSurface output head cost 0.0087 Dev AgenticBPB.
- **Optimizer, auxiliary losses, and exact-math kernels.** The swarm's validated recipe trains matrix weights with PE-NorMuonH and vector weights with RowEq-AdamH inside ShardedInklingMuonH, paired with Homotopy-Conjugate cross-entropy, detached multi-token prediction heads at offsets two and three, and 0.03 head dropout. Swarm-written Triton and Gluon kernels audited on the host for numerical equivalence kept the full ladder practical, summarized below.

### Tool-call format following and closing log-odds

Every turn must end in one valid tool call, and four failed tries end the episode. Baseline finals discard 1.8 to 2.8 percent of first tries, whereas swarm recipe finals discard 4.6 to 6.6 percent, with up to 4.7 percent left unclosed against 1.5 percent for the baseline.

The swarm recipe's token-class loss tags the closing token `"}}` as wrapper rather than argument. Over the last 40 percent of one pass, wrapper weight anneals from 0.36 down to 0.054 while competing argument tokens keep weight 1, shifting the optimal closing log-odds downward by 2.92 nats, the natural log of 1 over 0.054.<sup>4</sup> In Figure 7, measured closing log-odds fall 2.4 to 2.7 nats below the baseline over that same final 40 percent, and median bash commands stretch from 120 to 161 characters at 60 percent of the pass to 231 to 262 characters at the end, against the 122-character reference. Because Dev AgenticBPB scores only argument bytes, it is blind to this closing token.

<sup>4</sup> Menon et al., [Long-Tail Learning via Logit Adjustment](https://arxiv.org/abs/2007.07314), ICLR 2021, show that class weights act as a shifted prior repaired by an additive logit offset. Sabbaghi et al., [InfoSFT](https://arxiv.org/abs/2605.14967), 2026, report in their Figure 3 caption that down-weighting `<think>` leaves the model unable to learn the thinking format.

*Figure 7. Closing-token median log-odds on full Dev on the left and median bash command length on subset91 on the right from 10 to 100 percent of one pass across all four tiers of the baseline and the swarm recipe. The vertical grey line marks the anneal start at 60 percent, the horizontal grey line marks the 122-character reference agent median, and diamonds at 100 percent show swarm recipe finals with a 2.5-nat decode bias on the 20 closing tokens, restricted to the 2,048-token cap in the right panel.*

Adding 2.5 nats to the 20 closing tokens at decode time returns closing log-odds to baseline levels, pulls bash length back near reference in Figure 7, and cuts unclosed calls by 72 to 93 percent. Solved counts barely move because rescued episodes end in repeated actions, so all main-line numbers use the unchanged harness.

### Metric search and predictions

We searched 394 token-group BPB candidates over 71 checkpoints, selecting on Half A of the Dev sessions and confirming on Half B.<sup>5</sup> Adding thinking tokens at weight 0.1 to tool arguments, or scoring all model output tokens equally, lowers Half B leave-one-group-out deviance from 62.68 to 43.91 and 46.33. All bytes BPB is the worst of the baseline metrics at 80.54. A fitted two-feature formula reaches the lowest pooled deviance at 42.10, yet transfers poorly when fitted on the baseline and tested on the swarm recipe. Its deviance there is 62.8 against 18.6 for tool arguments plus 0.1 thinking.

<sup>5</sup> The 495 Dev sessions are split by session hash parity into two disjoint halves, with 252 sessions in Half A for candidate selection and 243 sessions in Half B for confirmation.

| Metric | Half B deviance | Baseline to swarm recipe | 12-checkpoint OOS LL |
|---|---:|---:|---:|
| Dev AgenticBPB | 62.68 | 33.3 | -34.0 |
| **Tool args + 0.1 thinking** | **43.91** | **18.6** | -31.5 |
| **Model output BPB** | 46.33 | 20.2 | -31.7 |
| Two-feature fit | 42.10 | 62.8 | **-30.3** |
| All bytes BPB | 80.54 | 62.3 | -33.5 |

Across the 12 later checkpoints graded after their predictions were written, the two-feature fit scores the highest binomial log-likelihood at minus 30.3. Next come tool arguments plus 0.1 thinking at minus 31.5 and model output BPB at minus 31.7. All bytes BPB comes in at minus 33.5, leaving Dev AgenticBPB last at minus 34.0. Rank order inside each ladder still holds. Below the BPB of every in-sample checkpoint, however, swarm recipe 905M solved fewer tasks than the output-token curves predicted. Against Dev AgenticBPB predictions, it solved 25 versus 28.2 at 80 percent, 28 versus 36.4 at 90 percent, and 34 versus 43.4 at 100 percent. Five swarm checkpoints from other architectures also have grades on the 91 tasks. On the same Dev AgenticBPB curve, sr-66 solved 14 against 14.7 predicted, sr-64 solved 13 against 11.5, sr-68 solved 11 against 12.6, sr-38 solved 8 against 9.4, and sr-63 solved 6 against 12.4.

### Architecture ablation

Every model below shares the 128,256-token Marin embedding and untied head totaling 131.33M parameters at width 512, matches 22.8M non-embedding parameters within 5 percent, and trains for 4,959 steps over 2.60B tokens under the fixed baseline trainer. The table lists all 19 runs: the 16 base architectures first and three single-pass controls below them, each sorted by Dev AgenticBPB. Among the controls, GAU++ ports the swarm's multi-head GAU plus SwiGLU trunk to 22.93M non-embedding parameters at 0.730 GFLOPs per token, reaching 0.1863, and GAU++ + DualSurface adds compile-away DualSurface embedding sharing at 0.1822, a 0.0040 gap under the 0.0042 two-standard-error noise bar. Full variant tables and training curves live in [the architecture section of the experiment page](https://wenhaochai.com/exps/swe-pretrain.html#arch).

| Architecture | Kind | Non-emb params | GFLOPs / token | Dev AgenticBPB |
|---|---|---:|---:|---:|
| Inkling 2 Mini with 3 loops | Base, looped | 22.77M | 1.073 | 0.1670 |
| Inkling 2 Mini with 1 to 5 loops | Base, looped | 22.77M | 1.073 | 0.1690 |
| SenseNova-Loop | Base, looped | 22.82M | 0.907 | 0.1935 |
| DeepSeek V4.1-Flash | Base | 23.01M | 2.772 | 0.1962 |
| Nemotron 3.5 | Base | 22.78M | 0.953 | 0.2011 |
| Qwen3.8 | Base | 22.79M | 0.843 | 0.2014 |
| **Qwen3** | Base | 22.82M | 1.135 | **0.2048** |
| Olmicro | Base | 22.79M | 0.645 | 0.2050 |
| Kimi K3 | Base | 22.75M | 0.786 | 0.2052 |
| DeepSeek V4 | Base | 22.96M | 0.764 | 0.2063 |
| GPT-OSS | Base | 22.45M | 0.833 | 0.2132 |
| GLM-5.4 | Base, looped | 23.01M | 2.192 | 0.2163 |
| Llama 3 | Base | 22.81M | 1.135 | 0.2203 |
| GAU | Base | 22.92M | 2.100 | 0.2268 |
| Ring-2.5 | Base | 23.01M | 0.661 | 0.2401 |
| DeepSeek-V3 | Base | 22.72M | 2.040 | 0.2410 |
| **Inkling 2 with 1 pass** | Control | **22.77M** | **0.729** | **0.1759** |
| GAU++ + DualSurface | Control | 22.93M | 0.730 | 0.1822 |
| GAU++ | Control | 22.93M | 0.730 | 0.1863 |

Figure 8 shows every leave-one-out run. A removed component's slot takes the standard Llama 3 or Qwen3 form, or nothing for an add-on, and the freed parameters go to FFN width, so non-embedding parameters stay within 0.2 percent of the full model. Where a removal left a model with no position signal, the run was repeated with RoPE attention in place of the removed layers.

*Figure 8. Leave-one-out effect of each component in 14 architectures, ordered by the full architecture's AgenticBPB, lowest first. Effect and noise band as in Figure 6. Green bars help and red bars hurt. A label of the form A vs B means the run replaced A with B. A plain name means the run removed the component. The two Ring-2.5 Lightning bars at −0.0565 and −0.0430 are clipped at the axis edge.*

### Exact-math training kernels

In the full-data ladder trainer, the first validated kernel set `gd_joint_opt` combines register-tiled Triton relative-bias attention, runtime-selected two-pass short-convolution backward kernels, and tail-only ZeRO-1 gradient-buffer clearing, cutting steady-state step times from 402.3 to 319.6 milliseconds at 22.8M, 648.6 to 518.8 milliseconds at 103M, 3,485.9 to 2,795.6 milliseconds at 341M, and 5,001.8 to 4,429.3 milliseconds at 905M, saving 221 H100-hours across the ladder with bit-identical first-step loss and checkpoint-resume parameter relative differences at or below 2.7e-6. On swarm recipe 905M, three further host-checked promotions lowered step time from a 4.42-second live median to 3.69 seconds with Hopper Gluon band attention at 30 percent of the pass, to 2.75 seconds with A2 attention kernels and A10 selective activation checkpointing at 50 percent, and to 2.63 seconds, 2,630.6 milliseconds in the host ABBA check, with A4 short-convolution kernels from 60 percent, all passing 8-GPU distributed parity gates with first-step loss differences at most 7.9e-5 and trajectory drift inside the bf16 rerun band. Full tables live in [the experiment page](https://wenhaochai.com/exps/swe-pretrain.html#speedrun-kernels).

### Evaluation temperature

A three-sample sweep across temperatures 0.3, 0.7, and 1.0 on baseline 340M final and swarm recipe 103M final set 0.7 as our default. Lowering temperature to 0.3 stayed within noise at plus 1.0 and minus 0.3 solved tasks while raising repeated-action loop rates from 60 to 77 percent and from 31 to 52 percent. Raising temperature to 1.0 lost 7.3 and 6.7 solved tasks as step-limit exits rose to 82 and 67 percent. On swarm recipe 341M final, temperature 0.3 solved 28.0 tasks per sample against 23.3 at 0.7, a difference of 4.7 with a standard error of 3.0, and its loop rate rose from 23 to 37 percent.

### Prose loss weight ablation

Holding thinking and prose loss weight at 1.0 instead of decaying it to 0.03 and 0.042 tests whether the decay causes the matched-Dev gap. At 22.8M, weight 1.0 raised Dev AgenticBPB by 0.0041 while lowering reply BPB by 0.0306 and all-token BPB by 0.0048. Over a full pass at 103M, weight 1.0 finished at 0.1068 Dev AgenticBPB versus 0.1061 for the default swarm recipe ladder, cut reply BPB by 0.0271, and solved 8 of 91 tasks, tying the default swarm recipe's 8.

### Multi-epoch study

Both ladders make one pass over the corpus. At 22.8M on a 10 percent slice of the corpus, a second pass lowered Dev AgenticBPB by 0.0050 from 0.1523 to 0.1473, compared with a 0.0075 drop from doubling fresh data to 20 percent. With fixed data and large compute, Kim et al.<sup>6</sup> combine repeated passes, tuned regularization, larger models, and ensembles to match the loss of a baseline given 5.17 times more data.

<sup>6</sup> Kim, Kotha, Liang, and Hashimoto. [Pre-training under infinite compute](https://arxiv.org/abs/2509.14786). ICLR 2026.

### Sampling noise at K=5 versus K=1

A single-sample count on the 91 tasks has a standard deviation near 3.2 tasks for baseline 340M final, and different checkpoints solve partly different task sets: baseline 906M final at 25 solves overlaps 6 of baseline 340M final's 15 solves. Five samples per task lowers the standard error of the mean to 1.4 tasks and reveals wider pass@5 headroom: baseline 340M final rises from 16.5 percent pass@1 to 46.2 percent pass@5, or 42 of 91, and swarm recipe 103M final rises from 7.9 percent pass@1 to 25.3 percent pass@5, or 23 of 91.

## Acknowledgements

We thank Jiacheng You and Bo Peng for helpful discussions; Thinking Machines Lab for [Inkling 2](https://thinkingmachines.ai/news/inkling-2-mini/); [nanoSWE](https://github.com/nanosweb/nanoswe) and the [nanoSWE project](https://www.nanoswe.com), whose `subset91` task list and Apptainer SWE-bench grading pipeline we use; [NextTransformer](https://github.com/Interactive-Active-AI/NextTransformer), which we shared with the speedrun swarm as a reference architecture codebase; [slowrun](https://github.com/qlabs-eng/slowrun), whose tiny, limited, and two-hour tracks we ported as reproduced SWE-PreTrain baselines; and [the nanoGPT speedrun](https://github.com/KellerJordan/modded-nanogpt), whose public records we ported as reproduced SWE-PreTrain baselines.

All experiment records and tables are on [the SWE-PreTrain experiment page](https://wenhaochai.com/exps/swe-pretrain.html), the training and evaluation code is at [github.com/wenhaochai/swe-pretrain](https://github.com/wenhaochai/swe-pretrain), the agent swarm framework is [Pumpkin](https://github.com/FrontierCS/Pumpkin), and the swarm's forum is a public git repository at [github.com/wenhaochai/swe-pretrain-swarm](https://github.com/wenhaochai/swe-pretrain-swarm).

## Citation

```
@misc{chai2026swepretrain,
  title        = {SWE-PreTrain: Small Agent Models From Scratch},
  author       = {Chai, Wenhao},
  year         = {2026},
  howpublished = {Blog post},
  url          = {https://wenhaochai.com/blogs/swe-pretrain.html}
}
```
