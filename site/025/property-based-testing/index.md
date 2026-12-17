# Property-based testing

Berreta Futura · 2026-12-01 · GUIDE · John Hughes, David MacIver, Hillel Wayne

[Article](https://berreta.franleplant.com/025/property-based-testing/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [Examples claim more than they show](https://berreta.franleplant.com/025/property-based-testing/#section-examples-claim-more-than-they-show)
- [How it works](https://berreta.franleplant.com/025/property-based-testing/#section-how-it-works)
- [Where properties come from](https://berreta.franleplant.com/025/property-based-testing/#section-where-properties-come-from)
- [The oracle problem](https://berreta.franleplant.com/025/property-based-testing/#section-the-oracle-problem)
- [Generators are part of the test](https://berreta.franleplant.com/025/property-based-testing/#section-generators-are-part-of-the-test)
- [What a green run covers](https://berreta.franleplant.com/025/property-based-testing/#section-what-a-green-run-covers)
- [When to reach for it](https://berreta.franleplant.com/025/property-based-testing/#section-when-to-reach-for-it)
- [Agents and properties](https://berreta.franleplant.com/025/property-based-testing/#section-agents-and-properties)

A unit test checks one example: this input, that output. A property-based test states a rule that should hold for every input, such as "decoding what I encoded gives back the original", and lets a library generate hundreds of inputs to try to break it. When an input breaks the rule, the library shrinks it to the smallest version that still fails, so the cause is plain to see. The method finds edge cases nobody thought to write down, for a few lines of code. Its limit is that you must be able to state the rule. A passing run means the rule survived the inputs the tool tried. It says nothing about rules you never wrote.

## Examples claim more than they show

David MacIver, who wrote the Python library Hypothesis, gives a typical test. It creates a project with a collaborator limit of 3, adds three users with addresses at one domain, and checks they are all on the team. It is called `test_can_add_users_up_to_collaborator_limit`.

The name makes a general claim. The test checks one case. A truthful name would mention three users, one domain and a limit of 3. Nothing in the test tells the reader which of those details matter. MacIver puts it this way: we treat tests as specifications, but they are stories.

A property-based version lets the irrelevant details vary. The project name becomes any string. The users become any list of users with distinct emails, and the limit becomes the length of that list. The test now says what was meant.

## How it works

A **property** is a statement that must be true for every input in some range. A **generator** produces random inputs in that range; Hypothesis calls generators **strategies**. A **counterexample** is an input that makes the property false. **Shrinking** is the search for a smaller counterexample that still fails.

Here is a test from MacIver's work on the version control tool Mercurial:

```python
from hypothesis import given
from hypothesis.strategies import binary

@given(binary())
def test_decode_inverts_encode(s):
    assert fromutf8b(toutf8b(s)) == s
```

`@given(binary())` says: run this for arbitrary byte strings. This test found two bugs in Mercurial.

When a test runs, Hypothesis first tries any failing example saved from a previous run. If there is none, it generates inputs looking for one. If it finds one, it shrinks it and reports the result. Because failures are saved, a bug does not disappear by luck on the next run. MacIver calls this repeatable random testing.

Shrinking matters more than it sounds. MacIver tested Python bindings for Argon2, a password-hashing library, letting six settings vary. The reported failure was:

```
password='', time_cost=1, parallelism=1, memory_cost=8, hash_len=513, salt_len=8
```

Every value is at its minimum except `hash_len`, which is the smallest value that still fails. With 512 the bug vanishes. Above 512, a fixed-size buffer in the underlying C library made hashes that would not verify their own password. The raw random input would have been large and noisy. The shrunk one points at the cause.

## Where properties come from

Finding the rule is the hard part. A few patterns cover most cases.

- **It never crashes.** Feed arbitrary input and assert nothing beyond survival. MacIver ran this against BinaryOrNot, a library that guesses whether a file is binary or text. A three-byte string raised a Unicode decoding error, traced to a mismatch between what BinaryOrNot assumed about another library, Chardet, and what Chardet actually documented.
- **Round trip.** Encode, decode, compare. MacIver's favourite: formatting a random date as ISO 8601 and parsing it back with the dateutil library. `0005-01-01T00:00:05` came back as `0001-05-01T00:00:05`, year and month swapped. It happens only when the year equals the second. No person would have picked that input.
- **Invariants.** Some data must always satisfy a condition, such as keys in a binary search tree staying in order. John Hughes, co-creator of QuickCheck, the Haskell tool where the technique began, calls these validity properties: every operation should return a valid result.
- **Postconditions.** What must be true after a call? After inserting key `k` with value `v`, looking up `k` returns `v`, and other keys are unchanged.
- **Metamorphic properties.** Two related calls should give related results, even when neither result is easy to predict alone. Inserting two different keys in either order yields a tree with the same contents.

Hughes also describes model-based properties, which compare the code with a simpler reference version. They found bugs fastest in his study; a neighbouring article covers them.

## The oracle problem

An **oracle** is whatever tells you the right answer. For an input you did not choose, you cannot precompute the answer. Hughes calls this the oracle problem.

The obvious escape is to compute the expected result in the test. For a list `reverse` function, that means writing a second `reverse`. Hughes warns against it: "Avoid replicating your code in your tests." The copy costs as much as the original and repeats its mistakes.

The next escape is a weaker rule: reversing twice gives back the list. It passes, but so does a `reverse` that returns its input unchanged. A property is only as strong as the wrong programs it rules out.

Hughes planted eight bugs in a tree library and ran every property against each. Validity properties missed five of the eight. Properties that excluded awkward cases by precondition, such as requiring two keys to differ, missed bugs their stronger forms caught. Every bug was found by at least one postcondition and one metamorphic property, but no single property found them all. Write several, of different kinds.

## Generators are part of the test

Hughes's tree generator was built by inserting random keys. When he planted a bug in `insert`, the generator itself produced broken trees, and tests of `delete` and `union` failed for reasons that had nothing to do with those functions. His remedy is to test the generator: a property asserting that every generated input is valid, and another for every shrunk input. If those fail, fix them before reading any other failure.

Distribution matters as well. With plain integers as keys, a random key was absent from a random tree in about 80% of tests, so most of the effort checked that inserting one key did not create an unrelated one. Drawing keys from a smaller range raised the "present" share to about 55%. Collisions, the same value drawn in two places, are often where bugs hide.

When inputs carry constraints, Hillel Wayne advises against generating freely and discarding what fails, as Hypothesis's `filter` and `assume` do. Discarding is easy to write but slow, and the tool may run out of valid inputs. It is better to build only valid inputs, with tools such as `builds` and `composite` that let one drawn value shape the next. An exam answer list, for example, must be as long as the exam's answer key.

## What a green run covers

A pass means: the property you wrote held for every input the generator produced, in the number of runs made. QuickCheck runs 100 by default.

It does not cover properties you did not write. It does not cover inputs your generator never makes, or makes too rarely to matter. A weak property can pass wrong code. The space of possible inputs is endless, and any run visits a small corner of it. Hypothesis chooses that corner well, but it is still a corner.

## When to reach for it

Reach for it where a rule is easy to state and the inputs are many: parsers, serializers, encoders, data structures, date and number handling, and functions with several configuration options. A crash test costs one line and suits almost anything that takes untrusted input.

It is harder where the only way to state the right answer is to rewrite the code. Code with side effects needs sequences of operations as test cases; Hughes notes that state-machine modelling tools exist for this, and other articles in this issue cover them.

MacIver's advice on starting: convert a couple of existing example tests into properties, then ask in code review, "Can this test be a property-based test?" He also warns that a team-wide day of writing properties tends to find a lot of bugs.

## Agents and properties

Writing good generators has always taken time and skill. Ephyra, an open-source research library from Datadog, hands that work to coding agents. Engineers define properties; agents write generators and improve them using feedback from test runs, such as code coverage. Alp Keles reports that across 26 well-tested open-source systems this found 535 previously unknown bugs, of which maintainers have confirmed 373 and fixed 313. They include a database corruption in SQLite that had been in its code for nearly 13 years, a memory-safety bug in OCaml present for 24 years, and a PostgreSQL query of 670 bytes that needed nearly 100 GB of memory to parse.

The authors are careful about what this shows. Ephyra is experimental and not a supported product. They personally validated every bug report, and they say the results do not yet validate Ephyra's design choices.

For daily work, two requests to an agent are worth making. Ask it to read a module and propose properties. When a bug is fixed, ask it to state the general rule the bug broke and add that as a property, so the whole class of bug stays caught. Then read each property yourself. An agent that derives a property from the code may copy the code's mistakes into the test, which is the replication Hughes warned against. The agent can write the generator; deciding what must be true remains your job.

Figure · [Ephyra workflow from an engineer-defined property to agent-optimized testing and reported bugs.](https://berreta.franleplant.com/025/property-based-testing/#figure-figure-1)

## Original sources

- [In praise of property-based testing – Increment: Testing](https://increment.com/testing/in-praise-of-property-based-testing/) · 2019-08-01
- [How to Specify It!: A Guide to Writing Properties of Pure Functions](https://research.chalmers.se/publication/517894/file/517894_Fulltext.pdf)
- [Hypothesis](https://hypothesis.works/articles/what-is-hypothesis/) · 2016-07-24
- [Property Testing with Complex Inputs](https://www.hillelwayne.com/post/property-testing-complex-inputs/) · 2020-06-19
- [Ephyra: A new agentic property-based testing library to find the bugs you missed](https://www.datadoghq.com/blog/ai/agentic-property-based-testing-with-ephyra/) · 2026-11-24
