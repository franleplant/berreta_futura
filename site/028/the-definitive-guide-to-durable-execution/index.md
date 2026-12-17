# The definitive guide to Durable Execution

Berreta Futura · 2026-12-06 · ARTICLE · Tom Wheeler

[Article](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [The problem](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#section-the-problem)
- [The platform](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#section-the-platform)
- [It virtualizes execution](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#section-it-virtualizes-execution)
- [It isn’t limited by time](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#section-it-isn-t-limited-by-time)
- [It preserves state automatically](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#section-it-preserves-state-automatically)
- [It is hardware agnostic](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#section-it-is-hardware-agnostic)
- [Why it matters](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#section-why-it-matters)

Durable Execution is crash-proof execution. A crash can still happen, but it has no consequence: work resumes in a new process, possibly on another machine, with every variable restored, and continues as if the failure never happened. Developers can then write for what the application should achieve instead of for everything that might go wrong. The result is more reliable applications, simpler code, and faster development.

## The problem

Developers spend significant time writing code to detect and handle failures. Professor Flaviu Cristian observed that this code often accounts for more than two-thirds of all code in a production system. Modern applications are distributed systems, with many more points of failure, and expectations of reliability have never been higher.

> Failures are inevitable.
> Durable Execution makes them inconsequential.

## The platform

A Durable Execution platform provides an abstraction that insulates code from crashes. Most platforms call it a workflow, though the term isn't universal, and relatively few systems called "workflow engines" actually provide Durable Execution. Platforms differ in how they work, but four characteristics apply to all of them.

## It virtualizes execution

Normally a crash ends execution and loses both the variables' values and the knowledge of which statement runs next. Durable Execution spreads execution across a series of processes. Suppose an application with five steps completes A and B, then crashes during C. Work resumes in a new process with the results of A and B intact. If a hardware failure then kills that process during D, execution resumes on a new machine and continues to the goal. To the developer, it looks like one uninterrupted run.

## It isn't limited by time

An execution may take a fraction of a second to process a payment or several years to manage a loan. Without Durable Execution, an onboarding program that emails customers over a year might need a scheduler and a database. With it, a for-loop and a sleep statement are enough:

```
function Notifier(String username) {
    // notify customer at each defined interval
    for interval in [1, 7, 30, 60, 90, 180] {
        sleep(Time.days(interval))
        sendNotification(username)
    }
}
```

A single call can wait seconds or months.

## It preserves state automatically

Developers often copy values into an application database only to guard against a crash, then load them back. With Durable Execution, all variables, including local ones, are durable, so that database and its code aren't needed for this purpose. There are still good reasons to use one, such as reporting.

## It is hardware agnostic

Fault-tolerant hardware may reduce the likelihood of failure but can never eliminate it, and it offers no protection against software defects such as a divide-by-zero error or a kernel panic. Durable Execution builds reliability into the software. It runs on virtual machines or containers, in local data centers or the cloud, and overcomes crashes whether they come from software or hardware.

## Why it matters

As the UNIX filesystem lets us think in files instead of disk sectors, and databases let us think in records instead of serialization formats, Durable Execution lets developers stop writing retry logic, timeout logic, state persistence, and external scheduling. Imagine how much simpler your application would be if it just couldn't fail. Platforms vary in their capabilities, advantages, and limitations, but all of them change how developers build and run production applications.

Figure · [With Durable Execution, the same run spans three processes: the first completes A and B and fails at C, the second completes C and fails at D, and the third completes D and E.](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/#figure-figure-2)

## Original sources

- [The definitive guide to Durable Execution](https://temporal.io/blog/what-is-durable-execution) · 2025-05-06
