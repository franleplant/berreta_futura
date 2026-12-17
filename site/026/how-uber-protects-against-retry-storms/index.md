# How Uber Protects Against Retry Storms

Berreta Futura · 2026-11-30 · ARTICLE · Deepanshu Mehndiratta, Alok Srivastava, Vibhor Dhingra, Ankit Srivastava

[Article](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [The problem](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#section-the-problem)
- [Why fewer retries cost little](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#section-why-fewer-retries-cost-little)
- [How ownership works](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#section-how-ownership-works)
- [Edge cases](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#section-edge-cases)
- [In production](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#section-in-production)

Retries don't know where an error came from, so every hop retries it, and a failure deep in the call chain multiplies traffic on the way up. We fixed this with error ownership. A service that fails without any downstream failing claims the error. A service that only passes an error along unclaims it. Callers retry claimed errors and don't retry unclaimed ones. In production this brought the max retry storm radius across our user-facing APIs from up to 25 down to 3, and the average from 20 to 2.

## The problem

Take a chain A → B → C → D → E → F → G, with Ƞ requests arriving at A. If D starts failing and every hop retries once, requests double at each hop: D and everything below it serve 8 × Ƞ.

A 10% retry budget at every hop cuts that to 1.33 × Ƞ. If only C retries D, and A and B don't retry at all, D through G serve 1.1 × Ƞ.

Budgets help, but they're manually configured and blind to amplification across services. Translating downstream error codes upstream doesn't scale at Uber, because of large fan-in and fan-out and call flows that keep changing.

## Why fewer retries cost little

With a 10% budget and one retry, a callee at 90% availability or better still looks like 99% or better to its caller. Beyond that, perceived availability falls off: 80% becomes 88%, and 70% becomes 77%.

This assumes errors are independent and that retries lead to recovery. In real failures, such as service overload, bad database hosts, database overload, or sharding issues, that often doesn't hold. During high error rates, errors are less likely to be random, won't benefit from more retries, and might cause further degradation.

## How ownership works

If a service fails because an outbound failed, its error is a symptom. If no outbound failed and it still errors, it's the cause and owns the error. Our Service Dependency Analysis Solution correlates inbound failures with outbound failures and sets the `x-uber-error-claim` header:

| Callee error claim | Caller retries? | Caller propagates |
|---|---|---|
| Claimed | Yes | Unclaim |
| Missing | Yes | Unclaim |
| Unclaimed | No | Unclaim |

With A → B → C, if C returns a claimed error, B retries C. If that fails, B returns the error to A unclaimed, and A doesn't retry. When a downstream sends no header, the first node to notice unclaims the error, so the disturbance stays local.

## Edge cases

**Coincidental errors.** The solution blames downstreams first and itself last. If A fails on its own at the same moment a fail-open dependency fails, A may wrongly unclaim. In one example, 1.9 of 10 such errors would be wrongly unclaimed. Six months of data show this is extremely rare. In the worst case, for 80% of edges with over 100 callee failures a minute, the caller also failed about 2% of the time, which gives 0.396 of 10. The solution also remembers failure patterns and unclaims only when inbound failures correlate with fail-close outbound failures. This eliminates the risk.

**At-least-once retries.** Many services don't retry their fail-close outbounds, so taking retries away from their callers would cost availability. The retry middleware now signals whether the retry criteria were met, and the solution uses that signal to decide whether to own the error. We add no new retries, and this works only if at least one service in the chain retries. It eliminated availability drops in our call chains.

**Context drops.** If context breaks inside C, C can't link its failed call to D with the request from B, so it claims the error. B retries C, then returns the error to A unclaimed, and A stops. With one retry at every node, this halves the requests to B through D. With 5 nodes left of A, the worst case without ownership propagation would have been 32 times more requests.

## In production

Error ownership runs across Uber's service mesh, in the retry middleware and the Service Dependency Analysis Solution. Services get it without writing their own error handling.

On November 18th, 2025, a Core Entity service more than 5 levels deep began returning a very high error rate because of an infrastructure issue. With simple retry budgets alone, the degraded service would have seen a 46%–135% traffic increase. Ownership stopped retries at its immediate callers, some of which were kept from making up to 200,000 additional requests. Counting the stopped retries at their ancestors, aggregated at the root, we could stop 9.5 million spurious requests.

A retry is worth making only where the error was born.

Figure · [Seven blue circles labeled A to G connected by rightward arrows in a straight horizontal line.](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#figure-figure-1)

Figure · [Seven circles labeled A to G in a row with arrows; D is highlighted in red.](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#figure-figure-2)

Figure · [Flowchart for handling errors in service S, detailing claim and unclaim logic based on downstream call outcomes.](https://berreta.franleplant.com/026/how-uber-protects-against-retry-storms/#figure-figure-3)

## Original sources

- [How Uber Protects Against Retry Storms](https://www.uber.com/us/en/blog/protecting-against-retry-storms/) · 2026-09-17
