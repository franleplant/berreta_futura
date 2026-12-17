# The Strands Harness and Harness SDK now support Rust

Berreta Futura · 2026-12-06 · ARTICLE · Arron Bailiss

[Article](https://berreta.franleplant.com/028/the-strands-harness-and-harness-sdk-now-support/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [Why Rust](https://berreta.franleplant.com/028/the-strands-harness-and-harness-sdk-now-support/#section-why-rust)
- [Your first agent](https://berreta.franleplant.com/028/the-strands-harness-and-harness-sdk-now-support/#section-your-first-agent)
- [What’s in the preview](https://berreta.franleplant.com/028/the-strands-harness-and-harness-sdk-now-support/#section-what-s-in-the-preview)
- [How we built it](https://berreta.franleplant.com/028/the-strands-harness-and-harness-sdk-now-support/#section-how-we-built-it)

Today we're releasing the Strands Harness and the Strands Harness SDK in Rust as a v0.1.0 developer preview: the `strands-harness` and `strands` crates. It's the same agent you get in Python and TypeScript, with the same system prompt, built-in tools and context management, behind an idiomatic Rust API. On AWS Lambda, the Rust agent had a median cold start of 50 ms and peak memory of 48 MB, against 635 ms and 195 MB for TypeScript and 2,428 ms and 192 MB for Python. We built both with Strands Factory, which we're open sourcing this week. While the version starts with 0, breaking changes come in minor releases.

## Why Rust

Agents are showing up where startup time, memory and concurrency matter: serverless functions that scale to zero, services holding thousands of sessions, edge devices and robots. Rust compiles to a native binary with no runtime to boot, manages memory without a garbage collector, and runs async work across every core with Tokio.

We ran the same agent in all three languages on Lambda (arm64, 1,024 MB, Amazon Nova on Amazon Bedrock) and took the median of 100 runs:

| | Rust | TypeScript | Python |
|---|---|---|---|
| Cold start | 50 ms | 635 ms | 2,428 ms |
| Peak memory | 48 MB | 195 MB | 192 MB |

A 50 ms cold start makes scale-to-zero practical even for interactive requests.

Infinity, a research runtime from AWS and UC Berkeley, goes further. While an agent waits on a tool, the runtime saves its conversation and suspends it, so an idle agent costs about as much memory as its history. That fits 75,000 concurrent agents in the 8 GB of a Raspberry Pi 5. We're experimenting with integrating it, and we'll share more soon.

Rust is also a language agents write well. The compiler checks types, ownership and thread safety before anything runs, and its errors usually say how to fix the problem. A coding agent reads the error, makes the change and builds again.

Compiled doesn't mean rigid. Your application and its tools are compiled; what the agent does with them is decided by the model at runtime. The agent can even write Python that chains and parallelizes its tools, run in Monty, an interpreter written in Rust with no access to the filesystem, network or environment.

## Your first agent

```bash
cargo add strands-harness strands
cargo add tokio --features macros,rt-multi-thread
```

```rust
use strands_harness::{HarnessAgentOptions, create_harness};

#[tokio::main]
async fn main() -> strands::Result<()> {
    let mut agent = create_harness(
        HarnessAgentOptions::builder().model("bedrock/global.anthropic.claude-opus-5-5").build(),
    )
    .await?;
    agent
        .invoke("Research the top three vector databases, compare pricing and limits, and write it up in comparison.md")
        .await?;
    agent.shutdown().await
}
```

In our run, the agent needed five pricing pages and fetched them with one script in a single tool call. Context management kept previews of the two large results and archived the full text. The run took just under two minutes, with 11 model calls and 11 tool calls, and 80% of the tokens processed came from the prompt cache. The session and six memory notes were left on disk for next time.

Custom tools are async functions marked `#[tool]`. `stream` hands you each event as it happens, and `invoke_with` can return a typed struct validated against its schema. Every default can be overridden.

## What's in the preview

Version 0.1.0 includes the entire Harness: the tuned prompt, shell, file, web and search tools, programmatic tool calling, subagents, skills, context management, prompt caching, sessions, long-term memory, human, model or Cedar tool approval, and OpenTelemetry tracing. The SDK covers Bedrock, Anthropic, OpenAI and your own models, MCP tools, multiple agents and pluggable storage.

The API will keep improving based on your feedback.

## How we built it

Two of us spent several days designing it with the Strands Factory agent, producing a spec of nearly 20,000 words with 77 binding decisions and a 14-phase plan. The factory built the first version from it. Every change passed lints, tests and doc builds, and each phase went to three reviewer agents.

The factory logged 291 decisions it made on its own. People reviewed every one, and we revised 24, about 8%, mostly API naming and design. We validated the result in our own products before release.

Start with the Harness quickstart or the Rust SDK quickstart. The source lives in the harness-sdk repository on GitHub.

## Original sources

- [The Strands Harness and Harness SDK now support Rust](https://strandsagents.com/blog/strands-agents-rust-harness-sdk/) · 2026-11-30
