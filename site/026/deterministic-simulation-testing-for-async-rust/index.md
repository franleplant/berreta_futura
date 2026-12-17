# Deterministic simulation testing for async Rust

Berreta Futura · 2026-11-30 · ARTICLE · Shikhar Bhushan

[Article](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/) · [Issue 26](https://berreta.franleplant.com/026/index.md)

- [What we test](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/#section-what-we-test)
- [Four things to tame](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/#section-four-things-to-tame)
- [Where it leaked](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/#section-where-it-leaked)
- [Turmoil plus MadSim](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/#section-turmoil-plus-madsim)
- [Result](https://berreta.franleplant.com/026/deterministic-simulation-testing-for-async-rust/#section-result)

Deterministic simulation testing (DST) shakes out edge cases and reliably reproduces the bugs that turn up. At S2 we built it for a Rust codebase on Tokio by blending Turmoil’s simulated network with MadSim-style `libc` overrides for time and entropy. Each run randomly charts a path through a huge state space, yet every choice flows from a single RNG seed. We can now take a failing seed from CI and reproduce it on our Macs, and our DSTs have found 17 notable issues.

## What we test

Unit tests can be made plenty deterministic. DST differs by exercising a lot of scenarios, like a property test, with a whole-of-system mindset, like an end-to-end integration test.

We check invariants in two places. Mainline code should be liberal with assertions; for a database it’s far better to loudly crash when ACID properties are involved. I think Rust picked the right defaults here: it is a rare expensive check that we allow to compile away with `debug_assert!`. From the client side, we verify durability after a crash and API semantics around concurrent operations.

We don’t *want* panics in production, so the test synthesizes chaotic interactions over extended simulated time. We run it on every PR, every commit, and in thousands of nightly trials.

## Four things to tame

- **Execution:** single-threaded, to eliminate scheduler noise.
- **Entropy:** every RNG has a known seed.
- **Time:** no physical clocks.
- **I/O:** nothing outside the simulation.

Tokio helps. It has a single-threaded scheduler; its clock can run paused, advancing only on `sleep()` (use `tokio::time::Instant`, not `std::time::Instant`); and its internal RNG, used for choices like a `tokio::select!` branch, can be seeded.

For I/O we adopted Turmoil, which runs many hosts on one thread over a simulated network and can inject latency and crashed processes. Each networked service runs as one or more hosts, using Turmoil’s `TcpListener` / `TcpStream` behind a compile-time feature. Coding to minimal interfaces let us swap metadata and object storage for in-memory emulators that also run as hosts.

## Where it leaked

The simulations ran, but not completely deterministically. CI failures wouldn’t reproduce on our Macs, and sometimes not even between runs on the same platform. `TRACE` logs showed differences like timestamps in HTTP packets.

Threads and network were under control. Time and randomness were not: every dependency is a possible source of both, and Turmoil’s approach wasn’t comprehensive enough to cover them. Rust’s `HashMap`s are also randomized for DOS prevention; we could seed our own, but not our dependencies’. Controlling the world is hard, hence the space for a startup like Antithesis. We felt we were closing in, though, and weren’t ready to fold.

## Turmoil plus MadSim

MadSim, used in RisingWave, overrides `libc` symbols to control time and entropy. We kept Turmoil’s ergonomics and added that trick in a crate we pushed to GitHub, mad-turmoil:

- `rand` overrides `getrandom`, `getentropy`, and (Mac-only) `CCRandomGenerateBytes`, drawing from an RNG statically initialized with `set_rng()`.
- `time` overrides `clock_gettime` with Turmoil’s clock, scoped by a `SimClocksGuard` to avoid issues when the process tears down.

## Result

We’re deterministic. A “meta test” in CI reruns the same seed and compares `TRACE` logs; they conform down to the last bytes on the wire.

Production usage will always bring surprises. Still, there’s relief in maturing the system in simulated time and catching a lot of problems early. Our tally of notable issues found by DST stands at 17, from nuances of our external APIs and internal protocols to plain old deadlocks.

## Original sources

- [Deterministic simulation testing for async Rust](https://s2.dev/blog/dst) · 2025-04-02
