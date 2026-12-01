---
source_ids:
- in-praise-of-property-based-testing-increment-te-3068aed6
- how-to-specify-it-a-guide-to-writing-properties-276f05cc
- hypothesis-4228ad80
- property-testing-with-complex-inputs-28f01934
- ephyra-a-new-agentic-property-based-testing-libr-e197f1c3
content_mode: guide
label: GUIDE
---

An ordinary test checks one case: `reverse([1, 2, 3])` should give `[3, 2, 1]`. A property-based test states a rule meant to hold for every input, such as "decoding what you encoded gives back the original," and lets a library generate hundreds of inputs to try to break it. When an input breaks it, the library shrinks that input to the smallest one it can find, so you see the cause and little else. The method finds edge cases nobody thought to write, and it costs very little code. Its price is that you must be able to say what "correct" means without rewriting the program. A green run means the rule held for the inputs tried. It says nothing about rules you never wrote or inputs the generator never makes.

## From a story to a claim

David MacIver, who wrote the Python library Hypothesis, starts from a typical test. A project has a collaborator limit; the test creates a project with a limit of 3, adds three users named alex, kim and pat at the same email domain, and checks that all three are on the team. It is called `test_can_add_users_up_to_collaborator_limit`.

The name makes a general claim. The test checks one instance of it. MacIver's point is that example-based tests "make far stronger claims than they are actually able to demonstrate." We treat them as specifications, but they are stories, full of details whose relevance nobody states. Does the limit have to be 3? Does the shared domain matter? The test does not say.

The property-based version lets those details vary:

```python
@given(text(), lists(models(User), unique_by=lambda u: u.email))
def test_can_add_users_up_to_collaborator_limit(self, project_name, collaborators):
    project = Project.create(name=project_name,
                             collaborator_limit=len(collaborators))
    for c in collaborators:
        project.add_user(c)
    for c in collaborators:
        self.assertTrue(project.team_contains(c))
```

Any name, any list of users with distinct emails, a limit equal to their number. The test now says what it means.

Three terms:

- A **property** is a statement that should be true for every valid input.
- A **generator** produces random inputs of a given shape. Hypothesis calls its generators **strategies**: `text()` for strings, `lists(floats())` for lists of floats, and so on, composed like building blocks.
- **Shrinking** is the search, after a failure, for a smaller input that still fails.

## How a run works

The commonest first property is the round trip: serialize, deserialize, compare. MacIver recommends it from the start, because nearly every application serializes its state somewhere and that code usually has bugs.

```python
@given(datetimes())
def test_can_parse_iso_format(dt):
    formatted = dt.isoformat()
    assert formatted == parse(formatted).isoformat()
```

Run against the `dateutil` library, this test failed on `0005-01-01T00:00:05`, which the parser read as `0001-05-01T00:00:05`, swapping year and month. The bug appears only when the year equals the second. MacIver judges it very unlikely that a human tester would have found it.

When Hypothesis runs a test, it:

1. Checks its local database for an input that failed before.
2. If none, tries to generate a failing input.
3. If it finds none, passes the test.
4. If it finds one, shrinks it.
5. Reports the shrunk input.

The first step matters. Once a failure is found, the test keeps failing on it until the bug is fixed. MacIver calls this "repeatable random testing": a bug does not vanish by chance. The other side is that a hard bug may take several runs to appear at all. His round-trip test on Mercurial's UTF-8 encoding found two bugs, but he warns it may pass a few times first.

QuickCheck, the Haskell library where the method began, runs 100 random tests by default.

## Shrinking

Random inputs are large and messy, which puts you back to asking which details matter. Shrinking answers that question for you.

MacIver's team tested Python bindings for Argon2, a password-hashing library: hash a password with random settings, then verify it. The reported failure:

```
password='', time_cost=1, parallelism=1, memory_cost=8, hash_len=513, salt_len=8
```

Every setting is at its minimum except `hash_len`, which sits at the smallest value that still fails. Replace 513 with 512 and the bug disappears. A hash longer than 512 bytes overflowed a fixed-size buffer in the C library; hashing seemed to work, but the hash would not verify the password.

John Hughes, co-author of QuickCheck, shows the same effect with a deliberately false property, `reverse(xs) == xs`. QuickCheck almost always reports `[0, 1]`: a list needs two different elements to break the rule, and 0 and 1 are the smallest pair.

## What properties look like

Finding properties is the hard part. Hughes, in "How to Specify It!", sorts them into kinds, tested on a binary search tree with eight planted bugs:

- **Never crashes.** Feed in anything and assert nothing. MacIver tested BinaryOrNot, a library that guesses whether bytes are text or binary, with only `is_binary_string(s)` on random bytes. It crashed with a Unicode error, because BinaryOrNot assumed a contract from the Chardet library that Chardet did not actually follow.
- **Round trip.** `decode(encode(x)) == x`.
- **Validity.** Every operation returns a well-formed result; for a search tree, keys stay ordered. Necessary but weak: Hughes notes that if every function returned the empty tree, all validity properties would pass.
- **Postconditions.** What should be true after one call? After inserting key `k` with value `v`, finding `k` returns `v`, and other keys are unchanged.
- **Metamorphic properties.** Related calls give related results. Inserting two different keys in either order gives a tree with the same contents. The first draft usually needs fixing: Hughes's failed because inserting the same key twice depends on order ("the last insertion wins"), and again because different orders build different tree shapes holding the same data.
- **Model-based properties.** Compare the result to a much simpler model, such as a sorted list of pairs. In Hughes's study these found every bug and found them fastest. They belong to the model-based testing article later in this issue.

## The oracle problem

To check an output you need to know the right output. This is the **oracle problem**. For `reverse`, the obvious property is `reverse(xs) == predict_rev(xs)`, but `predict_rev` is `reverse` written again. Hughes calls this both expensive and low in value, since any misconception in the code gets copied into the test. His rule: "Avoid replicating your code in your tests."

The usual escape is to check a relation instead of a value. `reverse(reverse(xs)) == xs` needs no expected output. It is also weak: a `reverse` that returns its input unchanged passes. Properties tend to be either strong and costly or cheap and porous, and you often need several to close the gaps.

Preconditions open gaps of their own. Hughes's "weak" metamorphic properties excluded equal keys to avoid an awkward case, and missed bugs that lived exactly in that case.

## Green about what

A passing property tells you the rule held for the inputs the generator produced. Each word in that sentence hides a limit.

**The inputs produced.** Hughes measured his tests and found that in almost 80% of them the chosen key was absent from the random tree, so most effort went to checking that inserting one key did not create an unrelated one. Drawing keys from a smaller range brought "present" to about 55%. Collisions matter: if two integers are drawn uniformly from the whole 64-bit range, a test of `x != y` will in practice never fail. Libraries let you label cases and print the distribution. Look at it.

**The generator.** Generators are code and can be wrong. Hughes built test trees by repeated insertion; when he planted a bug in `insert`, the tests for `delete` and `union` also failed, because they had been handed invalid trees. His advice is to test your tests: check that every generated input, and every shrunk one, is valid.

**Valid inputs.** Real data has preconditions. Hillel Wayne's example is an exam and a student's answers, which must have the same length. Hypothesis's `filter` and `assume` discard bad inputs, which is easy but slow, and may leave too few valid cases. Building valid inputs directly, with `builds` or `@composite`, is better:

```python
@s.composite
def exam_instance(draw):
    exam = draw(s.from_type(Exam))
    n = len(exam.answer_key)
    answers = draw(s.lists(s.one_of(s.none(), s.integers(1, 5)),
                           min_size=n, max_size=n))
    return ExamInstance(student=1, exam=exam, answers=answers)
```

**The rule.** Everything you did not state goes unchecked. The space of possible inputs is, for practical purposes, endless; a few hundred draws are a lamp carried through a corner of it, and the property decides what you look for there.

## When to reach for it

Reach for it on serialization and parsing, data structures with invariants, functions with many configuration options, and boundaries where your code relies on someone else's library. It is weaker where you cannot say what correct means, and plain properties fit pure functions best: Hughes notes that code with side effects needs tests built from sequences of operations, usually through state-machine models.

MacIver's advice on starting is to start small. Convert a couple of existing example tests, then ask in code review: "Can this test be a property-based test?" If a whole team spends a day on it, he warns, "You will probably find an awful lot of bugs!"

## Agents and properties

Writing good generators has always taken time and skill. Ephyra, an open source library from Datadog described by Alp Keles in November 2026, divides the work: engineers define properties, and coding agents write and improve the generators, using feedback from test runs to push into code not yet covered. Across 26 well-tested open source systems, the team reported 535 previously unknown bugs; maintainers have confirmed 373 and fixed 313. Among them were a database corruption in SQLite nearly 13 years old and a PostgreSQL parsing bug at least 21 years old, in which each extra level of nested `BETWEEN` doubled time and memory. Keles is careful about what this shows: evidence that agent-driven generator improvement works, not yet a validation of Ephyra's design. The team still checked every bug report by hand.

For a programmer who now reviews more code than they write, the method suits the work. An agent can read a function and propose properties; you judge whether they say what you mean. An agent can turn each fixed bug into a property, so the next variant of it is caught. Then ask the questions that decide what a green result covers: what the generator produces, how often the interesting cases occur, and whether the generator itself has been tested.
