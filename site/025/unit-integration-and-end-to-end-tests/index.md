# Unit, integration and end-to-end tests

Berreta Futura · 2026-12-01 · GUIDE · Martin Fowler, Ham Vocke, Kent Beck

[Article](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [Unit tests](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/#section-unit-tests)
- [Integration tests](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/#section-integration-tests)
- [Contract tests](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/#section-contract-tests)
- [End-to-end tests](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/#section-end-to-end-tests)
- [The pyramid](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/#section-the-pyramid)
- [The blind spot](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/#section-the-blind-spot)
- [When agents write the tests](https://berreta.franleplant.com/025/unit-integration-and-end-to-end-tests/#section-when-agents-write-the-tests)

Most automated tests check the cases someone thought of. A unit test checks one small piece of code on its own: fast, precise, cheap. An integration test checks that your code talks correctly to something outside it, such as a database or another service. An end-to-end test drives the whole running system the way a user would. Each layer catches failures the others miss, and each costs more than the one below. The usual advice is a pyramid: many unit tests, fewer integration tests, very few end-to-end tests. Suites built mostly from end-to-end tests turn slow and flaky, and people stop trusting them. All three layers share one weakness: they confirm the cases you imagined and say nothing about the rest. Now that AI agents write tests by the hundred, writing them is no longer the hard part. Knowing what a green run proves is.

## Unit tests

An automated test runs part of your software with chosen inputs and compares the result with an expected value. Ham Vocke's structure for it is "arrange, act, assert": set up the data, call the code, check the answer. It passes ("green") or fails ("red").

A **unit** is the smallest piece of code you choose to test alone: usually a function, a method or a class. Martin Fowler says the team decides, and that "however you define it doesn't really matter."

A unit usually calls other code, its **collaborators**. A **test double** replaces a collaborator with a fake that answers the same calls with canned responses. A **stub** returns fixed answers; a **mock** also records how it was called. Tests that fake every collaborator are **solitary**; tests that use real collaborators and fake only the slow or awkward ones are **sociable**. Fowler prefers sociable tests. Vocke uses both and says the choice matters less than writing the tests.

Vocke's example: a controller greets a person found by last name.

```java
given(personRepo.findByLastName("Pan"))
    .willReturn(Optional.of(new Person("Peter", "Pan")));

String greeting = subject.hello("Pan");

assertThat(greeting, is("Hello Peter Pan!"));
```

The repository is stubbed, so no database runs.

**Good at:** speed and precision. Mike Wacker of Google writes that "one tenth of a second is considered slow for unit tests," and a failing one tells you to look only inside that unit.

**Bad at:** showing whether the pieces fit. A unit test of a Spring controller, Vocke notes, never checks that the URL, the HTTP verb or the parameter parsing are wired correctly.

Vocke adds a rule: test observable behaviour, not internal structure. Ask "given x and y, is the result z?", not "did it call A, then B?" Tests tied to structure break on every refactor and stop acting as a safety net.

**Green means:** this piece works, provided everything around it behaves as the doubles pretend.

## Integration tests

An **integration test** checks your code against something outside it: a database, the filesystem, a queue, another service's API. Vocke prefers **narrow** ones, which test one boundary at a time with local stand-ins for other services. His rule of thumb: write one wherever data is **serialized** (turned into bytes or text to send or store) or **deserialized** (turned back).

His weather client test runs Wiremock, a fake HTTP server, on a local port. It serves a saved JSON response, and the test checks that the client parses it into "Rain."

**Good at:** proving your code can connect, write, read and parse.

**Bad at:** fidelity. The test trusts its stand-in. Vocke's repository test runs against in-memory H2 rather than the production PostgreSQL, which he calls "risky business." If the real weather API changes, the Wiremock test still passes.

**Green means:** your code works with this database or this fake.

## Contract tests

A **contract** is the agreed shape of an interface between a **provider**, which serves data, and a **consumer**, which uses it. A **contract test** checks that both sides still honour it. In a **consumer-driven contract**, a pattern Ian Robinson described in 2006, each consumer writes down only what it needs, and the provider runs all those expectations in its own build.

With the tool Pact, the consumer's test produces a "pact file" of the requests and responses it expects, and the provider replays it against its own service. One file now checks both the fake and the real thing.

Robinson is careful about limits: consumer-driven contracts "do not necessarily reduce the coupling between services." They expose hidden coupling so teams can negotiate it. They also need a closed community; a public API cannot run tests for every stranger who calls it.

**Green means:** the provider gives each known consumer what that consumer said it needs.

## End-to-end tests

An **end-to-end test**, also called a broad stack test, runs the whole deployed system, usually through its user interface. A tool such as Selenium drives a real browser: open the page, click, type, check the text.

**Good at:** confidence that the real thing works for a real user.

**Bad at:** nearly everything else. Vocke calls them "notoriously flaky": browser quirks, timing and pop-ups cause false failures. They are slow, need the whole system running, and often have no clear owner.

Wacker describes a composite team that required 90% of its nightly end-to-end tests to pass. A day before the deadline the pass rate was 5%, because sign-in was broken and almost every test signs in. A partner's bad build and a lab hardware failure spoiled later days. They finished a week late at 89.54% ("rounds up to 90%, close enough"). The tests did catch real bugs. But Wacker's point is that a failing test does not directly benefit the user; a fix does. Tests earn their keep through a feedback loop that is **fast**, **reliable** (red is believed) and **isolating** (it points at the broken lines). End-to-end tests are weak on all three.

So keep few. Vocke suggests the handful of journeys that define your product: for a shop, search, add to basket, check out.

**Green means:** this journey worked, in this environment, on this run.

## The pyramid

Mike Cohn's **test pyramid** gives this a shape: a wide base of unit tests, a middle of integration tests, a narrow top of end-to-end tests. Google, Wacker reports, suggests a 70/20/10 split "as a good first guess," with the mix differing by team. Avoid the **ice-cream cone** (mostly end-to-end tests) and the **hourglass** (end-to-end tests doing work that integration tests should do).

Vocke's rules against duplication: if a high-level test finds a bug no low-level test caught, write the low-level test. Push each check as far down as it will go, and delete higher tests that add nothing, even ones that were hard to write.

Kent Beck's "Test Desiderata" names the properties worth wanting, among them **deterministic** (same code, same result), **fast**, **specific** (a failure's cause is obvious) and **predictive** (if all pass, the code is fit for production). Some pull against each other: making tests more predictive of production makes them slower. That tension is the pyramid. Low tests are fast and specific; high tests are predictive.

## The blind spot

Every test above is an example. Someone chose an input and wrote down the expected output. The space of inputs is a library with more volumes than anyone will read, and each test opens one book at a marked page. Ten thousand green unit tests say nothing about the empty string nobody tried, or two requests that arrived together.

A test can only ask the questions its author thought to ask.

The rest of this issue covers techniques that generate inputs, explore messy runs, check models and prove properties.

## When agents write the tests

An agent can write the controller test above, and a thousand like it, in minutes. Volume is no longer evidence of care. A suite written by the agent that wrote the code may test what the code does rather than what it should do, and share its blind spots.

The reviewer's questions:

- Does each test check behaviour, or mirror the implementation?
- Should it sit lower in the pyramid?
- What does this fake assume about the real service?
- Is there a contract, and who runs it?
- For each green result: green about what?

Name the layer, the behaviour and the edge cases when you ask. Then read the assertions, not the count.

## Original sources

- [The Practical Test Pyramid](https://martinfowler.com/articles/practical-test-pyramid.html) · 2018-02-26
- [TestDesiderata](https://testdesiderata.com/)
- [Unit Test](https://martinfowler.com/bliki/UnitTest.html) · 2014-05-05
- [Consumer-Driven Contracts: A Service Evolution Pattern](https://martinfowler.com/articles/consumerDrivenContracts.html) · 2006-06-12
- [Just Say No to More End-to-End Tests](https://testing.googleblog.com/2015/04/just-say-no-to-more-end-to-end-tests.html) · 2015-04-22
