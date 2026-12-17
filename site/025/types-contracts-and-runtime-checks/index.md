# Types, contracts and runtime checks

Berreta Futura · 2026-12-01 · GUIDE · Alexis King, Hillel Wayne, Martin Leucker

[Article](https://berreta.franleplant.com/025/types-contracts-and-runtime-checks/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [Types: one check for every input](https://berreta.franleplant.com/025/types-contracts-and-runtime-checks/#section-types-one-check-for-every-input)
- [Parse, don’t validate](https://berreta.franleplant.com/025/types-contracts-and-runtime-checks/#section-parse-don-t-validate)
- [Contracts: the terms of a function](https://berreta.franleplant.com/025/types-contracts-and-runtime-checks/#section-contracts-the-terms-of-a-function)
- [Runtime verification: a watcher on real runs](https://berreta.franleplant.com/025/types-contracts-and-runtime-checks/#section-runtime-verification-a-watcher-on-real-runs)
- [When to reach for each](https://berreta.franleplant.com/025/types-contracts-and-runtime-checks/#section-when-to-reach-for-each)
- [Why this matters more with agents](https://berreta.franleplant.com/025/types-contracts-and-runtime-checks/#section-why-this-matters-more-with-agents)

Three cheap kinds of check stand between code and its failures. A **type system** checks before the program runs that every value has the shape each function expects. Used well, it makes bad states impossible to write down. A **contract** states what a function requires on entry and guarantees on exit, and stops the program the moment either side is broken. **Runtime verification** watches a real run and reports whether it obeyed a stated rule. Types cover every possible input but can express only so much. Contracts and monitors can express almost anything but see only the runs that actually happen. All three are fast, always on and precise, which is what an agent editing code needs after every change.

## Types: one check for every input

A **type** is a label for a set of values: integers, lists of strings, non-empty lists. A **static type system** checks those labels at **compile time**, before the program runs. Its verdict therefore holds for every input, including the ones nobody thought to try. The space of possible inputs is a library no test suite could read to the end. The compiler checks every volume in it, but only for what is written on the spine.

Alexis King shows what this buys with a single function. In Haskell, `head :: [a] -> a` promises the first element of any list. The compiler warns that the function is **partial**, meaning it is not defined for every input: an empty list has no first element. There are two ways to make it **total**, defined for every input:

- **Weaken the result.** Return `Maybe a`, which is either a value or nothing. This works, but every caller must now handle "nothing", even a caller that has already checked the list is non-empty. King calls that redundant check "a bug waiting to happen". If the earlier check is ever removed, nothing warns the caller.
- **Strengthen the argument.** Accept only `NonEmpty a`, a list that by construction always has a first element. Now `head` cannot fail, and the check happens once, where the list enters the program.

## Parse, don't validate

King's slogan rests on two functions that check the same thing:

```haskell
validateNonEmpty :: [a] -> IO ()
parseNonEmpty    :: [a] -> IO (NonEmpty a)
```

Both reject an empty list. The first returns `()`, a type that carries no information, so whatever it learned is thrown away. The second returns a `NonEmpty a`, so the knowledge survives in the type and every later function can rely on it. King defines a **parser** as "a function that consumes less-structured input and produces more-structured output". By that definition the second function is a parser.

This matters because scattered validation produces what the 2016 paper *The Seven Turrets of Babel* calls **shotgun parsing**: checks "mixed with and spread across processing code", hoping one of them catches each bad case. A program built that way may act on part of its input before finding that another part is invalid, and then have to undo work it cannot always undo. Parsing everything at the boundary splits the program into two phases. Bad input can only cause failure in the first.

King's practical rules:

1. **Make illegal states unrepresentable.** If duplicate keys are a problem, accept a `Map`, which cannot hold duplicates, instead of a list of pairs.
2. **Push the burden of proof upward as far as possible, but no further.** Convert data into its most precise form as early as you can, ideally at the edge of the system.

**What a green build covers:** every code path handles the shapes the types describe. **What it leaves out:** anything the types do not encode. King admits some properties, such as "this integer lies in a range", are impractical to express directly. For those she suggests a **smart constructor**: a wrapper type whose only way in runs the check, so a validator at least behaves like a parser.

## Contracts: the terms of a function

Hillel Wayne builds contracts from a guessing game in which an AI keeps guessing numbers it has already tried. Whose job is it to prevent that? Wayne argues it is the caller's, and enforces the rule with `assert`. His favourite definition of `assert` is "a conditional which, if false, *indicates a bug in your program*."

```python
def make_guess(self, guess):
    assert guess not in self.guessed      # precondition
    if guess == self.target:
        self.over = True
    else:
        self.guessed.add(guess)
    assert guess in self.guessed          # postcondition
```

- A **precondition** is something the caller must guarantee before the call.
- A **postcondition** is something the function guarantees when it returns.

Together they form the function's **contract**. In Wayne's run, the postcondition failed at once. The code never recorded a guess that was correct, so a bug surfaced that no one had been looking for.

Wayne draws a firm line between contracts and types: "contracts make pretty bad type systems", and types make poor contracts. A contract can relate values to each other at runtime, for example "these three points are not colinear". A type system finds that hard. Contracts also separate two kinds of trouble. Expected bad input gets handled with guard code. Impossible input gets a contract and a crash, which keeps the bug next to its cause rather than twenty calls away.

**What a green run covers:** no clause failed on the executions you ran. **What it leaves out:** every execution you did not run.

## Runtime verification: a watcher on real runs

Martin Leucker and Christian Schallhart define **runtime verification** as checking "whether a run of a system under scrutiny satisfies or violates a given correctness property". Their key terms:

- A **trace** is a run of the system written down as a sequence of states or events.
- A **monitor** is "a device that reads a finite trace and yields a certain verdict".
- **Online** monitoring runs alongside the live system. **Offline** monitoring reads recorded traces afterwards.

Contracts check one function at a time. Monitors check rules about order and time, such as "no document is served before the user logs in".

The authors argue that a monitor needs at least three verdicts: **true**, **false** and **inconclusive**. Consider the rule "p never happens". Once p appears, the verdict is false. Until then, calling it true would mislead, because the next event could break it. Some rules can never be settled from a finite run. "Every request is eventually acknowledged" is one: any pending request might be answered next, and any later request might never be. The authors' refinement adds "presumably true" and "presumably false".

Their comparison with neighbouring techniques:

- **Versus model checking**, which examines every run of a model: a monitor checks one real run. It needs no model and works on black boxes, but proves nothing about runs not yet seen.
- **Versus testing**: a monitor left in production amounts to "testing forever".
- **A caution:** a monitor running on the same machine can change the system it watches, especially where timing matters. The authors note that the simple way out is dedicated monitoring hardware.

## When to reach for each

- **Types**, whenever data crosses into your program from outside: JSON, environment variables, user input. Parse it once, at the edge.
- **Contracts**, for rules that relate several values, or that types cannot hold without great effort.
- **Monitors**, when behaviour depends on an environment you cannot fully model, when you rely on code you cannot read, or as a second check on properties already proved, in systems where failure is costly.

## Why this matters more with agents

The points below go beyond what these authors wrote. They follow from what the techniques do.

- **Types give an agent a verdict on every edit.** King shows that if a function stops checking for an empty list, its return type must change and every caller fails to compile. An agent that weakens a guarantee is told immediately, and told where.
- **Contracts localize failure.** When an assertion fires, the agent learns which function broke which promise, which is far more useful than a failing end-to-end test.
- **Monitors catch what both missed**, in runs no one wrote a test for.

The weakness is symmetrical. An agent can widen a type, delete an assert or loosen a monitor, and the result will still be green. It will simply be green about less. When reviewing agent-written code, read the checks as closely as the code they guard.

## Original sources

- [Parse, don’t validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/) · 2019-11-05
- [Introduction to Contract Programming](https://www.hillelwayne.com/post/contracts/) · 2017-11-27
- [A Brief Account of Runtime Verification](https://christian.schallhart.net/publications/2009--jlap--a-brief-account-of-runtime-verification.pdf)
