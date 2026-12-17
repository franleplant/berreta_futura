# Migrating our Messages API to Rust

Berreta Futura · 2026-11-30 · ARTICLE · Lance Martin, Jake Eaton, et al.

[Article](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

- [Why migrate](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/#section-why-migrate)
- [Why tests weren’t enough](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/#section-why-tests-weren-t-enough)
- [Comparing against production](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/#section-comparing-against-production)
- [Verification loops](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/#section-verification-loops)
- [Lessons](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/#section-lessons)

Some problems are easier to check than to solve. Claude has done ambitious work where checking was easy, but a live system is different: users rely on quirks no test suite records. We met this when we moved our Messages API from Python to Rust. Claude wrote a first version of the core request path in about a week. Trusting it was harder. The Python API kept changing, Claude can answer the same request differently, and we couldn't read customer requests. So we made the production API itself the verifier. We tested Rust on live traffic, found where it differed, and sent agents to fix the differences. The Rust API uses about 70% less CPU per request and cuts median time to first token by about 20%. We never took the service offline or froze feature development.

## Why migrate

We wrote the Messages API in Python in 2023. Every request is validated, turned into a prompt, tokenized, and screened by safety classifiers. Every reply is sorted into text, thinking, and tool calls. Python added overhead at each step. From early 2024 to fall 2026, API traffic grew roughly 1,800 times.

We started with the usual advice and rewrote only the slow part: the parser for model output, called from Python. CPU use fell about 8% to 10%, but each token now crossed between Python and Rust three times. The gains didn't justify the complexity.

By May 2026, Claude was writing more than 80% of the code Anthropic merged. A full rewrite no longer looked out of reach. Verification, not generation, had become the bottleneck.

## Why tests weren't enough

We had about 700 integration tests. They had two problems.

- **They were coupled to Python.** The tests had to change with the code, so a pass could mean the code was right or that the test had been loosened. When we audited the ported tests, we found more than 100 weakened assertions.
- **They were incomplete.** Twenty binary options make over a million combinations. Tests cover only the ones someone thought of.

In April, Rust passed about 98% of its tests, yet only about a quarter of inputs matched on production traffic. One cause: Python escaped certain characters in JSON tool calls, such as an emoji, and Rust wrote them as is. In live traffic, one common bug shows up in every request that triggers it.

## Comparing against production

Running the same requests through old and new code is called shadowing. Common tools assume a request can run twice and that a service is deterministic. Neither held. A request had to count once toward a customer's limits and bill, and Claude's replies vary. So we ran the model once and replayed its output to Rust. Then we compared every stage before and after the model call, and required an exact match. Claude accepts almost any prompt, so a small deviation can change the reply without raising an error.

To protect privacy, we recorded the shape of each difference, not its text:

- **Checkpoints.** Both versions run the same steps. The first step where they differed showed roughly where the code differed.
- **Fingerprints.** We recorded where the difference began in the prompt and how the lengths differed. One bug tends to leave the same fingerprint on every request it touches, so we could group and triage.

## Verification loops

A single bug could produce hundreds of thousands of nearly identical records. Every 10 to 30 minutes a script grouped them and alerted a coordinating Claude agent only when a new kind appeared. The coordinator assigned a worker agent to it and opened a Slack thread where engineers could follow and steer.

**Inner loop.** At first, agents guessed a cause, opened a pull request, and waited for staging. Feedback took hours or days. We moved each agent into a cloud sandbox with both codebases and local checks. The input check built the prompt each version would send and compared them in under a second; an output check ran both against a fake model. Agents could see only the fingerprint, so each wrote its own request to reproduce the difference. If the versions matched, the guess was wrong. If they differed as the record did, the agent edited the Rust until they matched and added a test that failed on the old code.

**Human review.** A fix crossed into production only after PR review. In mid-May, Rust prompts lacked the web search tool's description, which Python fetched from an internal service. An agent copied the text into files Rust could read. The prompts matched and the local check passed. An engineer rejected it: Rust would still need to call the service before launch. A verifier can tell an agent whether outputs matched, but not whether the fix is good enough to ship.

**Outer loop.** We logged facts about each compared request, such as model and features, but not its text. Agents compared like requests on builds with and without a fix and watched for the fingerprint. If it remained, the work returned to the inner loop.

**Memory loop.** We didn't want engineers to make the same correction twice. After the web search rejection, the agent saved a note with the decision and the correct fix. Building that service call took weeks; meanwhile, agents read the note and linked new records to the known bug instead of writing workarounds. After one agent guessed at Python's behavior, an engineer made a rule to port exactly what Python did; another agent then found seven more guesses. In June, an agent grouped about 60 review comments into proposed rules, which an engineer edited and approved for CLAUDE.md. Some lessons became tests, lints, and a merge check requiring matching changes in Rust or an exemption.

## Lessons

The usual migration is the Ship of Theseus, replaced plank by plank. Claude now makes it possible to build an identically functioning ship alongside the first, even as the first keeps sailing and having its planks replaced. Once we trusted that the two behaved the same, we moved passengers over a few at a time.

- **Verification is the new bottleneck.** If writing code isn't the constraint, ambition can grow as long as Claude can verify correctness.
- **A production system can be a verifier** when tests or formal methods aren't enough.
- **Design the signal.** Checkpoints located each difference in the code; fingerprints told one bug from another.
- **Keep loops simple.** We put human judgment only into what counted as correct. Agents chose hypotheses, reproductions, and fixes; verifiers judged the result.
- **Move toward outer loops.** Engineers began inside the inner loop, moved to reviewing fixes, and ended writing the rules and checks agents worked within, relied on mainly for important judgment calls.

From August to October, CPU per request fell about 70% and memory per request more than 80%. Median time to first token for customers' Claude Code requests fell about 20% over a shorter period.

Figure · [Bar chart of API requests per day by month, from January 2024 to October 2026.](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/#figure-figure-1)

Figure · [Three rows, each sending a signal to a Claude agent.](https://berreta.franleplant.com/024/migrating-our-messages-api-to-rust/#figure-figure-3)

## Original sources

- [Migrating our Messages API to Rust](https://www.anthropic.com/research/migrating-api-to-rust) · 2026-11-25
