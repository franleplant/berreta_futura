# Why simple theorems are enough for real software

By Luke Champine, Harshikaa Agrawal, Aditya Tewari, Liam DeVoe, Archana Burra, Isabella Hampton, Rajashree Agrawal, Jason Gross · Theorem · December 10, 2026


[We recently verified zlib](https://theorem.dev/blog/proving-zlib/)—arguably the [most widely-deployed](https://www.sqlite.org/mostdeployed.html) piece of software on Earth—at the binary level. Beyond marking a milestone in verifying the software stack, zlib illustrates a core thesis: Because most code is optimized, simple theorems—short, program-agnostic statements like “this binary never crashes”—capture most of what matters about a program. In a highlighted example, we show how proving a memory safety theorem about a zlib optimization requires a lemma about the optimality of Huffman codes. Because such theorems are easy to audit and reuse across codebases, they offer a scalable path to formal verification without bottlenecking on human labor.

## Motivation

Formal verification has traditionally focused on functional correctness theorems, which directly specify the desired semantics of a program. This approach makes sense in a regime where writing the proofs takes far longer than auditing them. But today, agents can generate proofs in hours, making auditing the primary bottleneck. If you accept that [verifying all of the software](https://theorem.dev/blog/verified-software-stack/) should be a national priority, then the forcing function becomes very clear: *Who is going to audit all of the theorem statements?* We are not going to train 10,000 formal verification experts overnight. Nor can we risk a loss-of-control scenario by delegating these audits to the models themselves.

That leaves just one option: *Write theorems that scale*. Bespoke theorems for individual programs cannot keep pace with AI proof generation. The goal now is human-readable theorems that apply to thousands or millions of programs. By definition, this rules out program-specific functional correctness theorems. But it does *not* rule out program-agnostic theorems, like “this binary does not crash” or “these two binaries have equivalent behavior.” We refer to these as *simple* theorems, because they are generic, high-level, and straightforward to audit.

## Theorems from fuzz tests

How do we write simple theorems that still say something meaningful about a codebase? As described in our OSS-Fuzz work,

1 [LLMs are making formal software verification feasible at a much larger scale](https://theorem.dev/blog/formal-verification-at-scale/), Theorem and Anthropic, 2026.

fuzz tests give us a reusable template for writing theorem statements: applying the same program-agnostic theorem to each test proves its underlying property by implication. If a fuzz test crashes when an invariant is violated, proving that it never crashes proves that the invariant holds. Furthermore, proving that AddressSanitizer (ASan) instrumentation leaves a test’s behavior unchanged proves memory safety.

This is the approach we used to verify zlib. For example, one of the properties we verified was, “If you compress an input, then decompress it, you get the original input back.” This was expressed in the form of a fuzz test, which crashes if the input failed to “round-trip.” We proved that the test never crashes

2 For in-memory inputs up to 64 MB, and on-disk inputs up to 2<sup>63</sup> − 2<sup>16</sup> − 1 bytes.

; separately, we proved that its behavior does not change when instrumented with ASan.

## Proving zlib doesn’t crash requires Huffman optimality

Even when the theorems are program-agnostic, proving them still requires deep, program-specific lemmas. This is the sense in which simple theorems are *enough*: the lemmas they entail are entangled with correctness properties far beyond what the original theorem asked for.

To make this more concrete, let’s look at one of the lemmas in the zlib proof. zlib compression happens in two stages. First, a block of input data is converted into tokens; some of these encode the raw contents of the input stream, while others are *references* to earlier data, whose distances are looked up in a 512-entry table. Next, the tokens are converted into variable-length bit sequences using Huffman coding.

Fig. 1 · Reusing a buffer risks corruption

![A buffer of byte cells. Each step reads one 3-byte token and writes 5 bytes of output, so the write head gains 2 bytes per step, passes the read head, and overwrites part of a token that has not been read yet.](media/002.png)

To save memory, zlib doesn’t allocate separate buffers for the tokens and the bits; instead, it fills a buffer with a block’s worth of tokens, then encodes them in order, writing the bits into the same buffer as it goes. This type of reuse is a popular optimization, but it’s only safe if the reads always stay ahead of the writes. Otherwise, an unread token could be silently overwritten with arbitrary bits, producing subtle failures, such as a corrupted reference token that points outside the lookup table and triggers a crash. To prove zlib memory-safe, we had to show that this corruption cannot occur.

We proved that this buffer-reuse optimization is indeed sound. But doing so involved deep reasoning about Huffman codes (relying in part on an existing optimality proof), along with careful measurement of the overhead introduced by the zlib format. In other words, **proving that a compression library was safe entailed proving important facts about compression itself.**

## Why safety proofs get entangled with correctness

Why did a program-agnostic memory-safety theorem pull us so deeply into compression theory? The answer is that zlib, like virtually all code deployed in production, has been *optimized*. Optimization breaks abstraction barriers: when code is inlined and its checks are removed, memory safety stops being a local property of each function and becomes a global property of the whole program. Whereas a good programmer strives for clean separation of concerns, a good optimizer is the exact opposite, striving for a dense, interconnected web in which everything is tightly coupled to everything else.

3 A good example of this coupling is the hand-tuned assembly featured in [The Story of Mel](https://users.cs.utah.edu/~elb/folklore/mel.html), where instruction opcodes are reused as numerical constants. Flipping a single bit of such an instruction would break two different pieces of code for two different reasons.

As a result, it becomes hard to prove *anything* about this web without proving something about its correctness too.

To build intuition for this mechanism, consider a simpler example. In practice, optimization frequently means replacing simple, obviously correct code with contingent, program-specific code. The snippet below copies values from one array to another. The “obviously safe” approach is to check that every array access is in-bounds. With some basic reasoning, the check can be made more precise: if the largest index is in-bounds, then the rest are all safe too. Further analysis reveals a fact about reality itself—sorting an array does not change its length!—and this fact can be leveraged to elide the check entirely. The more deeply a program is understood, the more aggressively it can be optimized.

Fig. 2 · Bounds check elimination in Go

![Three versions of Go code that sort a into s and copy s back into a. Left: an if statement inside the loop aborts if i is at least len(a). Middle: one comparison of len(s) with len(a) before the loop. Right: no check at all, because sorting adds no elements.](media/003.png)

All three loops are safe, but the less the code checks at run time, the more the proof has to explain: a proof of the third has to use the fact that sorting never changes an array's length.

Similarly, the zlib developers could have taken the obviously safe approach: just allocate a separate buffer. But it is a brute fact of reality that zlib’s mathematical structure *permits* a single-buffer implementation. The optimization always existed somewhere in program-space, and with enough time and motivation, it was bound to be discovered. It doesn’t matter *how* it was discovered, whether by human intuition, a compiler pass, or even random search. What matters is that, if the optimization truly *is* sound, then formal verification must grapple with *why* it is sound. In doing so, it deepens our understanding—both of the program as a whole, and of the broader mathematical context in which the program exists.

## Takeaway

Proving lemmas about compression optimality will always be secondary to our main goal: securing the world’s software. Verification at that scale requires program-agnostic theorems, which used to look like a trade-off against deep understanding. As zlib shows, it isn’t. Sometimes, you get to have your theorem and eat it too.
