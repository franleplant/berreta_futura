---
source_ids:
- parse-don-t-validate-17065581
- introduction-to-contract-programming-e1e2ceee
- main-dvi-620bb6f4
content_mode: guide
label: GUIDE
---

Types, contracts and runtime checks are the cheapest forms of proof a programmer can buy.

- **Type:** a statement of which values a piece of data may hold. A compiler checks it for every possible input before the program runs.
- **Contract:** a statement of what a function requires from its caller and what it promises in return. It is checked each time the function runs.
- **Runtime verification:** watching a real execution and reporting whether it broke a stated rule.

Types cover every input but can express only a little. Contracts and monitors can express a great deal but see only the runs that actually happen. Together they turn a vague failure far downstream into a precise complaint at the exact place things went wrong.

## Types: closing off the impossible

Picture every value a function might ever receive as an endless catalogue: most entries sensible, some absurd, a few disastrous. A type closes off whole wings of that catalogue before anyone walks in. The check is static, meaning it happens when the code is compiled, not when it runs. So it holds for all inputs at once, at no cost while the program runs.

Alexis King uses a small Haskell example. Haskell is a language with a strict type system. Here is a function that returns the first element of a list:

```haskell
head :: [a] -> a
head (x:_) = x
```

The compiler warns that the function is *partial*: it has no answer for some inputs, here the empty list `[]`. A *total* function has an answer for every input. There are two ways to make `head` total.

**Weaken the promise.** Return `Maybe a`, which means "an element, or nothing." The function now compiles, but every caller must handle "nothing," even where it already knows the list is full. King lists three costs:

- The extra check is clutter.
- It may cost performance.
- It hides a bug waiting to happen. If someone later removes the earlier emptiness check, the "impossible" branch becomes real, and nothing warns you.

**Strengthen the input.** Accept only a list that cannot be empty:

```haskell
data NonEmpty a = a :| [a]   -- a first element, then a possibly empty rest

head :: NonEmpty a -> a
head (x:|_) = x
```

The emptiness check now happens once, where the data enters the program. After that, the type itself carries the fact that the list is non-empty. If someone removes that check, the code stops compiling. King judges this second approach "superior on all axes."

## Parse, don't validate

King's slogan rests on one distinction:

- A *validator* checks input and then discards what it learned. It returns nothing useful.
- A *parser* checks input and returns a more precise value that keeps what it learned.

```haskell
validateNonEmpty :: [a] -> IO ()          -- learns, then forgets
parseNonEmpty    :: [a] -> IO (NonEmpty a) -- learns, and keeps it
```

In King's definition, a parser is "a function that consumes less-structured input and produces more-structured output." It need not read text. Converting a list into a non-empty list counts.

The danger of validation has a name, *shotgun parsing*. It means checks scattered through the processing code in the hope that one of them catches each bad case. King quotes the 2016 paper *The Seven Turrets of Babel*: such a program may act on part of its input before discovering that another part is invalid. By then it may be impossible to undo what it already did. Parsing splits the program into two phases. Bad input can only cause failure in the first phase, before any data is acted on.

King's practical advice:

- **Make illegal states unrepresentable.** Use the most precise data structure you reasonably can. To forbid duplicate keys, take a `Map` instead of a list of pairs.
- **Push the burden of proof upward as far as possible, but no further.** Parse at the boundary of the system, before the data is used.
- **Treat a function that returns nothing but can raise an error "with deep suspicion."** It is probably a validator that should be a parser.
- **Use a smart constructor when the type system cannot express a rule.** "This integer lies between 1 and 31" is an example. Hide the raw constructor and expose only a function that checks the value first. A validator then behaves like a parser.

King is frank about the limits. Some invariants are genuinely hard to capture in types. Where all else fails, she advises at least leaving a comment that documents the invariant.

## Contracts: promises at the edge of a function

Hillel Wayne builds contracts up from a toy guessing game in Python. A bot guesses random numbers and repeats guesses it already made. Whose job is it to prevent that? Wayne argues the guesser should never make an illegal move. But the game should still refuse to continue if one arrives, because that move signals a bug.

The tool is `assert`. Wayne defines it as "a conditional which, if false, indicates a bug in your program." The program stops when the condition fails.

```python
def make_guess(self, guess):
    assert guess not in self.guessed      # precondition
    if guess == self.target:
        self.over = True
    else:
        self.guessed.add(guess)
    assert guess in self.guessed          # postcondition
```

- A **precondition** is what the caller must guarantee before the call.
- A **postcondition** is what the function guarantees when it returns.

Together they form the function's **contract**. In Wayne's run, the postcondition failed at once. It exposed that a correct guess was never recorded.

Wayne's case for contracts:

- They tell other developers what a function requires and what it guarantees.
- They separate *anticipated* bad behaviour from *impossible* behaviour. Ordinary guard code handles the first; contracts catch the second.
- They pin bugs in place. A broken precondition stops the program at the call, not twenty calls later. A broken postcondition after passing preconditions points into that one function body.
- They strengthen property-based testing, which means firing many random inputs at code. "All contracts hold" becomes a property you can test that way.

Contracts and types overlap but do different jobs. Wayne puts it bluntly: "contracts make pretty bad type systems," and "types make for poor contracts." A contract can relate values to each other at runtime, which most type systems cannot:

```python
def get_plane(p1, p2, p3):
    assert not colinear(p1, p2, p3)   # three points in a line define no plane
```

Some languages build contracts in:

- **D** has `in` and `out` blocks, plus *class invariants*: conditions checked before and after every method call on an object.
- **Ada 2012** lets a postcondition refer to a variable's value before the call, written `X'Old`.
- **Eiffel**, designed around contracts, adds named clauses and loop invariants. It also adds loop variants, which ensure that loops eventually terminate, and contract-driven test generation.

Elsewhere, Wayne says, plain asserts get you "pretty far."

## Runtime verification: watching the run

Martin Leucker and Christian Schallhart define runtime verification as checking "whether a run of a system under scrutiny satisfies or violates a given correctness property." The vocabulary:

- A **trace** is the sequence of states or events a program produces.
- A **monitor** is "a device that reads a finite trace and yields a certain verdict."
- **Online monitoring** checks the trace as the program runs. **Offline monitoring** checks recorded traces afterwards.

Properties are often written in linear temporal logic (LTL), a notation for statements about sequences over time. "Every file that is opened is eventually closed" is one. "Nothing bad happens before `init` is called" is another.

The authors argue that a monitor needs at least three verdicts: true, false and inconclusive. Take the rule "p never happens." While p has not yet occurred, calling the rule true would mislead, because the next event could break it. A good monitor reports false or true only when every possible continuation agrees. It also reports as soon as that is the case.

Some properties can never be settled from a finite run. "Every request is eventually acknowledged" is the authors' example. A pending request might be answered next, and a new request might never be. For such cases they propose refining "inconclusive" into "presumably true" and "presumably false."

Compared with neighbouring techniques:

- **Model checking**, covered later in this issue, examines all runs of a model of the system. Runtime verification examines one real run.
- That makes it usable on black-box code with no model at hand, such as library code shipped without source.
- It avoids the state explosion that comes from enumerating every possible state.
- Left switched on in production, the authors note, it becomes "testing forever."
- Its cost: a monitor running on the same platform can change the behaviour it observes, especially in real-time systems.

Runtime verification by itself only detects. Reacting to a violation belongs to approaches built on top of it:

- **Monitor-oriented programming:** the programmer attaches code to run when a property is violated.
- **Runtime reflection:** layers for logging, monitoring, diagnosis and mitigation.

## What a green result covers

| Check | A pass means | It says nothing about |
|---|---|---|
| Type | Every possible input has the declared shape | Facts the type cannot express, such as ranges, relations between arguments and timing |
| Contract | No stated condition failed in the runs that happened | Inputs never exercised, and conditions nobody wrote |
| Monitor | This trace did not violate the property so far | Other runs, or the future of this one, unless the verdict is final |

Each is only as good as what it states. A type with a loose shape passes loose data, and a missing assert catches nothing.

## When to reach for each

- **Types:** first, wherever the language allows, and above all at system boundaries where raw input becomes domain data.
- **Contracts:** when a rule depends on runtime values or on relations between them. They also mark where "this cannot happen" really means "this is a bug."
- **Runtime verification:** when the rule concerns order or time across many events. It also fits when you have no model or source, or want a second check on properties already tested or proved.

## Why this matters more with agents

An agent editing code needs feedback that is fast, precise and impossible to ignore. A type error arrives in seconds and names the line. A failed contract names the broken promise and the function that broke it. These checks give an agent a definite answer about the shape of every input and the obligations of every call. Without them, it has only a test suite that happened to pass.

A type is a proof the compiler writes for you.

The practical request to an agent follows from that. Ask it to parse at the boundary into precise types and to state preconditions and postconditions as asserts. Then, when it reports green, ask which of the three kinds of check produced that result.
