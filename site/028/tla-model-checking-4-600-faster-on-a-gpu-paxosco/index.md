# TLA+ Model Checking 4,600× Faster on a GPU: PaxosCommit in 3.65 Seconds

Berreta Futura · 2026-12-06 · ARTICLE · Praveen Perera

[Article](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [Why TLC is slow](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-why-tlc-is-slow)
- [Packing a state into a few integers](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-packing-a-state-into-a-few-integers)
- [The first GPU kernel was slow](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-the-first-gpu-kernel-was-slow)
- [One model, two drivers](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-one-model-two-drivers)
- [Fitting 2 billion states in 32 GB](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-fitting-2-billion-states-in-32-gb)
- [Testing against real specs](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-testing-against-real-specs)
- [When to use something else](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-when-to-use-something-else)
- [Trying it](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-trying-it)
- [What’s next](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#section-what-s-next)

I built warpspec to see how fast one desktop GPU could check TLA+. It compiles a spec and its `.cfg` into a fixed-size, bit-packed `no_std` Rust state machine, then searches the state graph on an NVIDIA GPU or on every CPU core. Speed doesn't matter if the answers are wrong, so on every model both checkers finish, warpspec must report TLC's exact distinct states, generated states, and depth. PaxosCommit with `RM = 3` has 1.36 billion distinct states. TLC on 24 workers takes 4 h 40 min, warpspec takes 74.9 s on 24 CPU threads, and it takes 3.65 s on an RTX 5090. The GPU checks safety only, everything must fit in memory, and specs need fixed types.

| Model | Distinct states | TLC (24 workers) | warpspec CPU (24 threads) | warpspec RTX 5090 |
| --- | ---: | ---: | ---: | ---: |
| EWD998, N = 4 | 248,006,200 | 401.5 s | 5.93 s (68×) | 0.121 s (3,318×) |
| LamportMutex, N = 4, maxClock = 5 | 561,679,480 | 1,824 s | 16.55 s (110×) | 0.473 s (3,856×) |
| PaxosCommit, RM = 3 | 1,357,590,081 | 4 h 40 min | 74.9 s (224×) | 3.65 s (4,600×) |
| EWD998, N = 4, pending ≤ 5 | 2,127,805,446 | — | — | 3.91 s |

CPU and GPU times are search time; TLC's are its reported totals. I didn't run TLC on the last row, and it doesn't fit in RAM on the CPU checker.

## Why TLC is slow

TLC does a plain breadth-first search: start from `Init`, evaluate `Next`, check invariants, store a 64-bit fingerprint, stop when a level finds nothing new. Profiling EWD998, 76% of the time went to computing next states, 22% to hashing and the seen set, and 0.4% to the queue.

The cost is dynamic typing. TLC interprets TLA+ over arbitrary nested values, which is why it checks almost any spec without asking for types. `tla-mc` and `everystate` are much faster than TLC but still keep dynamic value trees. On single-threaded PaxosCommit `RM = 2`, both take around 26 s; warpspec's generated CPU code takes half a second. Almost all of that gap is walking value trees to hash them, scanning message sets linearly, and copying records.

## Packing a state into a few integers

The compiler, `tla-gpu-gen`, reuses `tla-mc`'s parser, evaluates every constant from the `.cfg`, and fixes a type for each variable from `TypeOK` (or by expanding `Init` and `Next`). Then everything flattens:

- finite sets become bitsets, one bit per possible member;
- strings and model values become enums;
- records and fixed-key functions split into fields;
- bounded sequences become a length plus fixed slots;
- integers shift to start at zero and take only the bits their range needs. Unbounded ones get a few bits and a runtime overflow check, so nothing wraps silently.

With two resource managers, PaxosCommit's `Message` has 144 possible records. `msgs` becomes a 144-bit bitset, and the whole state fits in three `u64`s. Adding a message is one OR; checking membership is one AND. With three resource managers it's five words.

Before any GPU, this layout runs 13× to 73× faster than `tla-mc` on 24 CPU cores, and 47× to 123× faster than `everystate` on models that fit in memory.

## The first GPU kernel was slow

Each GPU thread takes a frontier state, computes its successors, hashes each, and inserts it into a global table with a 64-bit atomic compare-and-swap. If it's new, the thread checks invariants and appends it to the next frontier.

I set a bar: if the GPU couldn't beat 24 CPU cores by at least 10× on LamportMutex, I'd drop the project. My first kernel copied the hash, insert, and append into each of the 28 action branches, the way you'd write it on a CPU. It won by only 3.6× to 3.8×. Nsight Compute showed warps stalled about 95% of the time on instruction fetch, with fewer than 4 of 32 threads active on average.

The fix was to split each step. A thread first packs the enabled actions into a bitmask, then loops over the set bits, builds each next state in registers, and sends it through one shared emit path. LamportMutex fell from 4.21 s to 0.568 s, 26.9× over 24 CPU cores. The same split made the CPU build 3% slower. On an NVIDIA L40S the gap was wider still: PaxosCommit `RM = 3` went from about 40 s to 4.8 s.

## One model, two drivers

Each model is generated once as `no_std` Rust that pushes next states into a small `Sink` trait. The CPU driver implements it with a hash table and a `Vec`; the GPU kernel, with atomic compare-and-swap into VRAM. Rust monomorphizes `successors` for each sink, so there are no virtual calls. When the GPU disagreed with the CPU, I knew the bug was in the GPU driver, not the state machine.

Neither driver records parent pointers during the search. When an invariant fails or the model deadlocks, the host replays a bounded CPU search to that depth with parent pointers on and decodes a TLC-format shortest trace. The CPU driver also checks liveness and fairness. GPU mode is safety-only for now.

## Fitting 2 billion states in 32 GB

The seen table and frontiers live in VRAM. By default the table uses 8-byte slots: states under 64 bits get a lossless reversible hash, larger ones a 64-bit fingerprint, like TLC. PaxosCommit `RM = 3` uses about 26.4 GB of the 5090's 32 GB. A compact bucketed table takes about 5.9 bytes per state at 90% full, which is how `EWD998, pending ≤ 5` fits over 2.1 billion states. TLC's `SYMMETRY` is supported.

## Testing against real specs

Of the 191 exhaustive-search configs in `tlaplus/Examples`, warpspec compiles 152 and matches TLC with zero wrong counts or verdicts. It refuses the other 39 at compile time, naming the unsupported construct. I kept PaxosCommit out while building the compiler, then pointed it there; it exposed real gaps, like recursive functions inside `LET` and subtle TLC branch-counting rules.

## When to use something else

For general TLA+, use TLC: it handles the whole language, supports `VIEW`, spills to disk, and checks liveness on huge graphs. `everystate` is a fast zero-Java checker with no compile step. Apalache checks big models symbolically. warpspec is for when you want TLC's exact exhaustive check on a model too slow to run often, and your state has a fixed shape.

Limits:

- Everything must fit in VRAM, or RAM on the CPU. There's no disk spill yet.
- It uses `tla-mc`'s parser, not SANY, and needs fixed types. `VIEW`, infinite sets, runtime recursion, and stateful parameterized `INSTANCE` are refused. If warpspec isn't sure it can match TLC, it errors out instead of guessing.
- Editing a spec means recompiling Rust: about 6 s the first time, about 1.5 s per edit on CPU. TLC or `everystate` will beat it on tiny 1-second specs.

## Trying it

The CPU checker runs on Linux (x86_64, arm64) and Apple silicon macOS with Rust 1.89+ and a C compiler.

```bash
npx warpspec check Spec.tla
```

It finds the `.cfg` next to the spec, caches the runner in `~/.cache/warpspec`, and prints TLC-style output (or `--json`). With an NVIDIA GPU (CUDA 12.8+ driver) and `cuda-oxide` installed, it uses the GPU automatically; otherwise it falls back to all CPU cores. The committed PTX targets RTX 50-series (`sm_120`); other architectures need a quick rebuild.

## What's next

- Replace `tla-mc`'s parser with SANY or a Rust parser tested against it.
- Infer types and integer bounds without `TypeOK`, and support `VIEW` and stateful parameterized `INSTANCE`.
- Reach 5 or 10 billion states on one GPU with a batched spill tier to host RAM and NVMe.
- Move fairness and liveness checking onto the GPU.
- Add a remote backend for running GPU checks from a laptop.
- Plug warpspec into FuzzTLA as a third checker alongside TLC and Apalache.

Figure · [warpspec is 4,600× faster than TLC on PaxosCommit RM = 3: TLC on 24 workers 4 h 40 min, tla-mc on 24 cores 1 h 31 min, warpspec on 24 CPU threads 74.9 s, warpspec on an RTX 5090 3.65 s, on a linear scale; EWD998 is 3,318× and LamportMutex 3,856× faster than TLC.](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#figure-figure-1)

Figure · [warpspec's bit-packed state runs 88× fewer instructions than a dynamic value tree on PaxosCommit RM = 2.](https://berreta.franleplant.com/028/tla-model-checking-4-600-faster-on-a-gpu-paxosco/#figure-figure-2)

## Original sources

- [TLA+ Model Checking 4,600× Faster on a GPU: PaxosCommit in 3.65 Seconds](https://praveenperera.com/blog/tla-model-checking-4600x-faster-on-a-gpu/) · 2026-12-01
