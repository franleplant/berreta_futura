# Project C2: new AWS technique spots the rare bugs the most advanced models miss

Berreta Futura · 2026-12-06 · ARTICLE · Marc Brooker, Soonho Kong

[Article](https://berreta.franleplant.com/028/project-c2-new-aws-technique-spots-the-rare-bugs/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [Why rare bugs matter](https://berreta.franleplant.com/028/project-c2-new-aws-technique-spots-the-rare-bugs/#section-why-rare-bugs-matter)
- [What models miss](https://berreta.franleplant.com/028/project-c2-new-aws-technique-spots-the-rare-bugs/#section-what-models-miss)
- [Two real bugs](https://berreta.franleplant.com/028/project-c2-new-aws-technique-spots-the-rare-bugs/#section-two-real-bugs)
- [What’s next](https://berreta.franleplant.com/028/project-c2-new-aws-technique-spots-the-rare-bugs/#section-what-s-next)

We've been testing a way of finding bugs at AWS that combines agentic AI with automated reasoning, the field that uses mathematical logic to prove, disprove, or analyze how systems behave. On 22 popular open source projects, it found over 800 bugs, from complex race conditions to thread-safety issues, and we shared fixes with maintainers. We're also applying it to Amazon Aurora, Amazon DynamoDB, and Amazon EBS. Project C2 opens the technique to a limited number of customers, with plans to expand as we get companies onboarded. You don't need to be an expert in AI or automated reasoning to use it.

## Why rare bugs matter

In 2015, we saw a one-in-a-million error happen a few times a second on AWS. The odds weren't wrong: given a billion chances, a one-in-a-million event happens a thousand times. Today those errors happen thousands of times a second, and with agents, we expect a massive increase.

These aren't the vulnerabilities bad actors use, but they're just as important to address. Their effects range from losing a few bits of data to taking an entire system offline. They tend to concentrate in code that handles errors and failures, paths exercised rarely but vital when they are, since distributed systems are widely used because they're designed to tolerate failure.

## What models miss

There are 8x10<sup>67</sup> ways to order a deck of cards, so a well-shuffled deck is likely in an order nobody has seen before and nobody will see again. Concurrent systems at scale are a lot like that deck. Paxos can process a single round of agreement between three machines in over 90,000 orders; lost packets, retries, and duplicates grow that number exponentially. No human developer, or even a cutting-edge AI model, can consider them all.

Our experience suggests that even with frontier models, agents can't diagnose and fix these bugs. Tools built on known patterns or on a model's raw judgment miss edge cases. Pairing neural models with tools like the Lean theorem prover lets us reason about every order without trying each one: the model writes a proof, and like a proof of Pythagoras's theorem, it generalizes without testing every case.

Project C2 reads the code and documentation to build an understanding of what the system *should* do, then tries to prove the system does it. A mismatch means either its understanding of intent is wrong, and it loops back to improve it, or it has found a real bug. It then builds a test that exercises the bug in the real implementation, rates its severity, and develops, tests, and even proves the correctness of a fix.

## Two real bugs

We're finding bugs in distributed and single-system code, especially multithreaded code. In a popular Rust profiling library, we found nine thread-safety bugs, including one that could panic the reporting thread and lose later data.

In a popular in-memory database, every log write is followed by a request to the operating system to save data to disk. If that fails, an error flag blocks further writes. A background process can retry and clear the flag on success. On systems like Linux, though, the second success means only that data written *after* the failed try is on disk. After a reboot, critical data may be lost.

In a widely deployed Raft-based key-value store, servers hold leases on resources and keep them alive by checking in. The leader revokes expired leases in batches, confirming its leadership once per batch. If it loses leadership mid-batch, it keeps going, and may revoke leases the new leader has already reassigned. This is a distributed time-of-check to time-of-use bug, which could have been avoided by checking leadership before acting. It can cause arbitrary bad behavior: a cluster expected to have one payment processor could have two, double-charging customers.

We aren't picking on these high-quality projects. We've run this on hundreds of codebases and found similar bugs in nearly all of them. Every bug we reported came with detailed reproductions, often automated tests, and tested patches.

## What's next

Over the coming months, we'll add more automated reasoning techniques, from bug finding to regression testing. Customers can sign up for access on the [Project C2 page](https://aws.amazon.com/ai/agentic-ai/c2/).

## Original sources

- [Project C2: new AWS technique spots the rare bugs the most advanced models miss](https://www.aboutamazon.com/news/aws/aws-project-c2-finds-bugs-ai-models-miss) · 2026-11-30
