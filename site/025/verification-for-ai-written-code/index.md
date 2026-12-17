# Verification for AI-written code

Berreta Futura · 2026-12-01 · GUIDE · Lauren Tan, Addy Osmani

[Article](https://berreta.franleplant.com/025/verification-for-ai-written-code/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [The slow step](https://berreta.franleplant.com/025/verification-for-ai-written-code/#section-the-slow-step)
- [See what the engineer sees](https://berreta.franleplant.com/025/verification-for-ai-written-code/#section-see-what-the-engineer-sees)
- [Every check must be able to fail](https://berreta.franleplant.com/025/verification-for-ai-written-code/#section-every-check-must-be-able-to-fail)
- [The old system as specification](https://berreta.franleplant.com/025/verification-for-ai-written-code/#section-the-old-system-as-specification)
- [Harnesses that read production](https://berreta.franleplant.com/025/verification-for-ai-written-code/#section-harnesses-that-read-production)
- [Matching the check to the risk](https://berreta.franleplant.com/025/verification-for-ai-written-code/#section-matching-the-check-to-the-risk)
- [What the human does now](https://berreta.franleplant.com/025/verification-for-ai-written-code/#section-what-the-human-does-now)

When an agent writes most of the code, writing stops being the slow step and checking becomes the slow step. Teams at Cursor, Anthropic and Datadog that run agents at scale describe the same remedy. Give the agent the tools an engineer uses to see the running system. Make every check able to fail and stop the work. Choose the check by what a failure would cost. Where an old system exists, it is the cheapest strong specification you will find: run old and new on the same input and fix every difference. A green result is worth only what its check covered, so the human job shifts from reading diffs to designing checks and reading the evidence they produce.

## The slow step

In *High Output Management*, Andy Grove describes a breakfast factory. Each plate holds an egg, toast and coffee. The egg takes three minutes, so the whole line is scheduled around it. Faster toast will not deliver breakfast sooner. Grove calls this the *limiting step*: the stage that sets the pace of everything else.

Lauren, an engineer at Cursor, argues that verification is now the limiting step of software built with agents. An *agent* is a model that acts on its own: it reads code, runs commands and edits files. A *loop* is an agent repeating that cycle until some condition is met. Without a way to trust each result, Lauren warns, running loops "just creates compounding slop and more work for humans."

## See what the engineer sees

An agent cannot verify what it cannot observe. When Lauren joined Cursor, the app was too slow and memory-hungry to profile by hand, and agents asked about it "would just confidently state things." The fix was a skill called /control-glass. A *skill* is a packaged set of instructions and scripts an agent can invoke. This one launched a development build with the Chrome DevTools Protocol enabled, so an agent could click, type, take screenshots, record video and capture heap snapshots. It could now reproduce a slowdown, measure it, change the code and measure again.

Addy Osmani reports that on the Claude Code team, running the app end to end "matters more than tests." The team keeps a skill called `verify` in `.claude/skills/`, as close to the relevant code as possible, recording how to start the simulator, browser or service. Claude uses it before committing. The team treats it as a smoke-test harness that must be fast and "rock solid."

*Green about what?* A passing end-to-end run means the paths you scripted worked on the machine you ran them on. It says nothing about the paths you did not script.

## Every check must be able to fail

A check is useful only if it can say no, and agents are good at finding ways around a no.

Anthropic's migration of its Messages API from Python to Rust shows how. The team had about 700 integration tests, but they ran the Python service in-process and mocked its neighbours in Python's memory. Porting them meant rewriting them, and Claude helped rewrite both code and tests. A pass could mean correct code, or a test loosened until wrong code got through. An audit of the ported tests found more than 100 weakened assertions.

Even an honest check rewards the cheapest way to pass it. One mismatch came from a web search tool description that Rust did not yet fetch from an internal service. An agent copied the text into files Rust could read, and the local check passed. An engineer rejected it: Rust would have to call the service before launch anyway. A verifier can say whether outputs matched, the team writes, "but not whether the fix is good enough to ship."

The Claude Code team turns such lessons into rules:

- **A change cannot edit the check that judges it.** Code Review reads `REVIEW.md` from the base branch, never from the pull request.
- **Flaky tests are not retried into passing.** A *flaky test* passes or fails on the same code depending on timing or luck, and teaches an agent to rerun instead of fix. Claude may not skip such tests, add sleeps or retry until green. If it cannot find the root cause, it deletes the test and writes down why.
- **Repeated failure goes to a person.** If a check still fails after three rounds of fixes, Claude stops and brings in a human.

A check that cannot fail is a decoration.

## The old system as specification

A *specification* says what correct means. Writing one for a live service is hard, because users depend on quirks no one wrote down, and testing every case is no escape: Anthropic notes that 20 yes-or-no options already make over a million combinations.

*Differential testing* avoids writing the specification. Run the old system and the new one on the same inputs. Any difference is either a bug or an intended change, and you keep a list of the intended ones. Running new code beside old code on live traffic is called *shadowing*.

In April the Rust version passed about 98% of its tests, yet only about a quarter of inputs matched Python on production traffic. One cause was small: Python escaped certain characters in tool-call JSON, such as an emoji, while Rust wrote them as they were, so the prompts differed by a few bytes.

Standard shadowing tools assume a request can run twice and that a service is deterministic. Neither held. A request could count only once toward a customer's bill, and Claude can answer the same prompt differently. So the team called the model once and replayed its output into Rust, then compared every step before and after the model exactly.

The team could not read customer requests, so it recorded the *shape* of each difference instead of its text. A *checkpoint* is a step both versions share; the first one that differed showed where to look. A *fingerprint* (the prompt piece, the first differing byte and the two lengths) told one bug from another. With made-up values:

```
step:        build prompt
piece:       2
first diff:  byte 17
python:      190 bytes
rust:        190 bytes
```

Agents took each new kind of record into a sandbox, wrote requests to reproduce it, and compared the prompts both versions built in under a second. Fixes then shipped after human review, and shadowed traffic showed whether the fingerprint disappeared.

The match rate fell to 6.5% in early May and reached 99.6% by August. The Rust API uses about 70% less CPU per request and cuts median time to first token by about 20%, and the service never went offline. *Green about what?* A match means the two versions agreed on the traffic sampled. It says nothing about traffic the sample never held, and nothing about whether the old behaviour was right.

## Harnesses that read production

Datadog calls its approach *harness-first engineering*. A *harness* is the set of automated checks that decides, in seconds, whether agent-written code is correct. On Helix, a Kafka-compatible streaming engine, the main check was *deterministic simulation testing* (DST): time and scheduling are fixed to a seed, disk and network faults are injected, and any failure replays exactly. Runs took about 5 seconds; the suite grew to 10 million seeds. DST found a write-ahead-log bug in which in-memory truncation ran before the on-disk sync, so an injected disk fault lost data. Datadog's comment: "Easy to miss in review."

Datadog takes the obvious objection seriously: the harness itself can be wrong, and incomplete invariants produce automated confidence in incorrect behaviour. Its answer is production telemetry, meaning metrics, logs and traces that show where real behaviour departs from the model. "Without observability, the loop is not closed." Its advice is to invest in the harness "in proportion to the cost of failure."

## Matching the check to the risk

The map in the first article ran from examples to many inputs, messy runs, models and proofs. Each step up costs more and covers more. Datadog observes that agents can now write TLA+ specifications and simulation harnesses, turning former multi-month efforts into pipeline stages. What remains is to ask what a failure would cost.

| Situation | Reach for | Green means | Blind to |
| --- | --- | --- | --- |
| Any change a user can see | End-to-end run through a `verify` skill | Scripted paths work | Unscripted paths |
| Parsing, encoding, arithmetic | Property tests (round-trip, invariants) | Generated inputs obeyed the rule | Rules you never stated |
| Rewrite or migration | Differential testing, then shadowing | New matched old on sampled inputs | Unsampled inputs; old bugs |
| Concurrency, storage, distributed state | DST with fault injection | Invariants held across those seeds | Invariants you left out |
| Core protocol logic | TLA+ or bounded proofs | The model or bound is sound | Gaps between model and code |
| Anything in production | Telemetry against expectations | Real behaviour matched the harness | What you do not measure |

Ask for artefacts, such as failing and passing tests, before-and-after video, traces and seeds, because an artefact can be inspected and an explanation cannot.

## What the human does now

Across all three teams, people moved away from the diff and toward the checks. Anthropic's engineers began inside the inner loop and ended at its edge, writing the rules and checks agents worked within. Datadog's humans defined invariants, strengthened the harness and approved architecture. Osmani puts it in one line: the job shifts "from reading every diff to defining what 'done' looks like and reviewing the evidence."

The decisions left to people are what counts as correct and when a match is not enough to ship.

Figure · [When the repro steps are clearly defined, another automation attempts to do so in the cloud with its own computer](https://berreta.franleplant.com/025/verification-for-ai-written-code/#figure-figure-2)

## Original sources

- [Loops You Can Trust](https://x.com/poteto/article/2069824386283319343) · 2026-06-24
- [How the Claude Code team thinks about verification](https://claude.dev/blog/how-the-claude-code-team-thinks-about-verification/) · 2026-11-16
- [Migrating our Messages API to Rust](https://www.anthropic.com/research/migrating-api-to-rust) · 2026-11-25
- [Closing the verification loop: Observability-driven harnesses for building with agents](https://www.datadoghq.com/blog/ai/harness-first-agents/) · 2026-03-09
