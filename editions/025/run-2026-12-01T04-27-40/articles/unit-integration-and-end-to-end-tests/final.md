---
source_ids:
- the-practical-test-pyramid-93dce576
- testdesiderata-ae38b9de
- unit-test-9259b2c3
- consumer-driven-contracts-a-service-evolution-pa-7e40aa0f
- just-say-no-to-more-end-to-end-tests-9b9ec575
content_mode: guide
label: GUIDE
---

An automated test is a small program that runs your code on a case you chose and checks that the result is the one you expected. There are three main sizes. Unit tests check one small piece. Integration tests check the joint between your code and something outside it, such as a database or another service. End-to-end tests check the whole deployed system. Small tests are fast and stable, and when they fail they point at the fault. Large tests behave more like real users, but they are slow and flaky, and when they fail they tell you little about where. So the usual advice is many small tests, fewer middle ones, and very few large ones. Every size shares one limit: it checks only the cases somebody imagined. Now that agents can write tests by the hundred at almost no cost, having tests is no longer the question. The question is what the green result is green about.

## A test, plainly

Most tests follow three steps, which Ham Vocke calls *arrange, act, assert*. Arrange means setting up the data. Act means calling the code. Assert means checking the result. The BDD (behaviour-driven development) version of the same steps is *given, when, then*. Here is a unit test from Vocke's sample service, which greets people by last name:

```java
@Test
public void shouldReturnFullNameOfAPerson() {
    Person peter = new Person("Peter", "Pan");
    given(personRepo.findByLastName("Pan"))
        .willReturn(Optional.of(peter));            // arrange
    String greeting = subject.hello("Pan");         // act
    assertThat(greeting, is("Hello Peter Pan!"));   // assert
}
```

Here is what the green result covers. If the repository returns Peter Pan for "Pan", the controller builds this exact greeting. It covers nothing about the real database, nothing about whether `/hello/Pan` reaches this method, and nothing about a name containing an apostrophe. Every test has a boundary like this one. Learning to see that boundary is most of the skill.

## Unit tests

Martin Fowler admits that "unit test" has no settled definition. He does name three elements most people share: the tests are low-level, programmers write them with their ordinary tools, and they run much faster than other tests. What counts as a *unit* is up to the team. It might be a function, a class, or a small cluster of classes that belong together.

A unit usually has *collaborators*, meaning other code it calls. You can replace a collaborator with a *test double*, which is a stand-in that answers the same calls. A *stub* is one kind of double: it returns canned answers that you set up in advance. The `given(...).willReturn(...)` line above is a stub. A *mock* is another kind of double. Vocke warns that people use the two words interchangeably when they should not.

Jay Fields named two styles. *Solitary* unit tests replace every collaborator with a double. *Sociable* unit tests let the real collaborators run and replace only the awkward ones, such as a remote credit-card service. Fowler says he has stayed with the sociable style. When xunit testing began, he and Kent Beck rarely isolated units and "didn't find it difficult to track down the actual fault." Vocke uses both styles.

**Good at:** speed and isolation. Mike Wacker of Google writes that "one tenth of a second is considered slow for unit tests." A failing unit test sends you to one small piece of code.

**Bad at:** telling you whether the pieces fit together. Unit tests also go wrong when they mirror the code's internal structure instead of its behaviour. Vocke's test for the difference is to ask *"if I enter x and y, will the result be z?"* and not whether the method calls class A and then class B. If a test checks the sequence of calls, every refactoring breaks it, and the suite stops being a safety net. Two more of Vocke's rules belong here. Do not test trivial code such as getters and setters. If you feel you must test a private method, take that as a sign the class does too much and should be split.

## Integration tests

An integration test runs your code together with the real thing it talks to. Vocke uses the term narrowly: test one integration point at a time. Wacker uses it more broadly: a small group of units, often two, tested as a whole. Both agree on the purpose, which is to catch the failures that occur where things meet.

Vocke's rule for where to write them: anywhere data is *serialized* or *deserialized*, meaning converted to or from a format for storage or transport. That includes REST calls into your service, database reads and writes, calls to other services' APIs, queues, and the filesystem. A database test writes a record and reads it back:

```java
Person peter = new Person("Peter", "Pan");
subject.save(peter);
assertThat(subject.findByLastName("Pan"), is(Optional.of(peter)));
```

For an external service you run a fake server locally. Vocke uses WireMock to stand in for a weather API, returning a recorded JSON response. The test then checks that your client parses it.

**What the green covers, and what it leaves out.** Vocke names both gaps himself. His database test runs against an in-memory H2 database rather than the PostgreSQL used in production, which he calls "risky business." The fake weather server proves that your client can parse what the fake sends. If the real API changes, the test still passes. Vocke's answer to that second gap is the contract test.

## Contract tests, briefly

Every interface has a *provider*, which serves data, and a *consumer*, which uses it. The agreement between them is the *contract*. In Ian Robinson's *consumer-driven contracts* (CDC), each consumer writes down, as executable tests, only what it actually needs from the provider. The provider runs all of those tests in its build. When one fails, the provider knows exactly whom it is about to break. Pact is a common tool for this. It also produces the stub server consumers use in their own tests, which keeps the fake honest.

Robinson's example shows the payoff. A product-search service paid for an expensive legacy call to fill an `InStock` field, and no consumer used that field. With each consumer's expectations written down, the provider could see that removing the field was safe. Without them, every consumer had to change at once.

The limits are plain. Robinson says CDC suits a single enterprise or a closed community of services, and that "a breaking change is still a breaking change." CDC does not necessarily reduce coupling. It brings hidden coupling into view. Vocke adds that a public API such as the weather service will not run your tests for you.

## End-to-end tests

An end-to-end test drives the whole deployed system the way a user would. That might mean a real browser driven by Selenium, or real HTTP calls through REST-assured. Testing just below the graphical interface, through the API, is what Fowler calls a *subcutaneous* test. Vocke says end-to-end tests give "the biggest confidence" that the software works. He also says they are "notoriously flaky": they fail for reasons that have nothing to do with your change, such as timing, animations, and pop-ups. They are slow and costly to maintain. In a system of many services, nobody clearly owns them, and you cannot run them on your laptop.

Wacker's account of a Google-style team shows how a suite built mostly on end-to-end tests goes bad. The tests ran nightly against a shared environment, and a release needed 90% of them to pass. The day before the deadline, 5% passed, because sign-in was broken and nearly every test signs in. Later failures came from a partner team's bad build and from hardware faults in the lab. A broken save hid many smaller bugs behind it. Each fix took a day to confirm. The team shipped a week late, at 89.54%, "rounds up to 90%, close enough." The tests did catch real bugs. The cost of catching them that way was very high.

Wacker's diagnosis is that "a failing test does not directly benefit the user. A bug fix directly benefits the user." A test is worth what it does to speed up the fix. That requires a feedback loop that is fast, reliable, and isolates the failure, and end-to-end tests are weak on all three.

**When to reach for them:** for a handful of core user journeys. Vocke's example for a shop is to search, add to basket, and check out. "Everything more than that will likely be more painful than helpful."

## The pyramid

Mike Cohn's *test pyramid* gives the proportions. Unit tests form the wide base, a middle layer sits above them, and a thin layer of end-to-end tests sits at the top. Vocke keeps two rules from it: write tests at different levels of detail, and the higher the level, the fewer tests. Wacker reports that Google often suggests a 70/20/10 split as "a good first guess," and that the right mix differs by team. He names two shapes to avoid. The *ice-cream cone* is mostly end-to-end tests. The *hourglass* has many unit tests and many end-to-end tests but few integration tests, so end-to-end tests end up doing the integration tests' job.

Vocke adds two rules about duplication. If a high-level test catches a bug that no lower test catches, write the lower test. Push each check as far down the pyramid as it will go. A higher-level test should cover only what the lower tests cannot. A controller's unit tests cover its logic, so the HTTP-level test above them only needs to show that the endpoint answers.

Speed also decides the order of a build pipeline, the automated sequence of steps every change passes through. Fast tests run first and slow ones later. Fowler cites Kent Beck's rule of thumb that the suite run on every commit should take no more than ten minutes. The actual requirement is that it runs fast enough for people to run it often.

## What makes a test good

Kent Beck's *Test Desiderata* lists twelve properties. Those that matter most here:

- **Deterministic:** if nothing changed, the result does not change.
- **Fast:** it runs quickly.
- **Behavioral:** if the behaviour changes, the result changes.
- **Structure-insensitive:** if only the internal structure changes, the result stays the same.
- **Specific:** when it fails, the cause is obvious.
- **Predictive:** if all tests pass, the code is fit for production.

Beck notes that these pull against each other. Making tests more predictive tends to make them slower. That tension is the pyramid seen from another angle. His proposed way out is *composability*: test different dimensions of variability separately and combine the results, so that you get speed and predictive power together.

## Blind to what you did not imagine

Every test in this piece shares one weakness. Each checks a case its author thought of. The inputs a function can receive form a library far larger than any suite. Each example is one book taken from one shelf, and the shelves no one visited hold the books with the bugs. A green suite says that the cases written down behave as expected. It says nothing about the cases left out.

A test can only ask the questions its author thought to ask.

Vocke's partial remedy is *exploratory testing*: a person deliberately tries to break the running system, then turns each bug found into an automated test. That still depends on someone's imagination. The rest of this issue covers techniques that generate cases nobody wrote down.

## When agents write the tests

The sources predate this shift, so what follows is reasoning, not citation. Beck lists *writable*, meaning tests cheap to write relative to the code, as a virtue. An agent makes nearly every test cheap to write, so a large suite no longer shows that anyone took care. Several failures become easy to produce at scale: tests that mirror the code's structure instead of its behaviour, tests whose doubles are so thorough that they test only the doubles, tests that assert whatever the code currently returns rather than what it should return, and end-to-end tests stacked into an ice-cream cone.

The reviewer's job shifts accordingly. When asking an agent for tests, name the behaviour to check and the level to check it at. When reading the result, look at the assertions before counting the tests. For each test, ask which bug it would catch and which it would miss. Delete duplicates. Vocke is "rigorous" about this and warns against the sunk-cost fallacy. Above all, ask of every green result what, exactly, it is green about.
