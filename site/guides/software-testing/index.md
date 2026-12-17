# Software testing and verification

A practical guide to choosing property tests, mutation tests and deterministic simulation for different kinds of software failures.

[Reading guide](https://berreta.franleplant.com/guides/software-testing/)

## [When should you use property-based testing?](https://berreta.franleplant.com/guides/software-testing/#properties)

Use it when you can describe a rule more easily than you can list the cases. A serializer should round-trip any valid value through encoding and decoding. A property-testing library generates values, checks the rule and tries to shrink a failure to a small example. That example can become a regression test.

- [Property-based testing](https://berreta.franleplant.com/025/property-based-testing/) · [Markdown](https://berreta.franleplant.com/025/property-based-testing/index.md)
- [Ephyra: A new agentic property-based testing library to find the bugs you missed](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/) · [Markdown](https://berreta.franleplant.com/026/ephyra-a-new-agentic-property-based-testing-libr/index.md)

## [What does mutation testing tell you about a test suite?](https://berreta.franleplant.com/guides/software-testing/#mutants)

Coverage tells you whether a test ran a line. Mutation testing asks whether the test would notice a change to that line. If changing a strict inequality to an inclusive one leaves the suite green, try the boundary value. Check that the mutation can actually change an observable result before spending time on a new test.

- [Mutation testing](https://berreta.franleplant.com/025/mutation-testing/) · [Markdown](https://berreta.franleplant.com/025/mutation-testing/index.md)
- [A map of software verification](https://berreta.franleplant.com/025/a-map-of-software-verification/) · [Markdown](https://berreta.franleplant.com/025/a-map-of-software-verification/index.md)

## [How can you reproduce a distributed failure?](https://berreta.franleplant.com/guides/software-testing/#replay)

Control the clock, the network and the order in which tasks run. With deterministic simulation, a seed can replay an unlucky sequence of events, such as a timeout followed by a late response. The hard part is getting every relevant source of randomness under the simulator’s control. The Rust case study shows what that takes for asynchronous code.

- [Deterministic simulation testing](https://berreta.franleplant.com/025/deterministic-simulation-testing/) · [Markdown](https://berreta.franleplant.com/025/deterministic-simulation-testing/index.md)
- [Deterministic simulation testing for async Rust](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/) · [Markdown](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/index.md)
