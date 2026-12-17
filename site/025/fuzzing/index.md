# Fuzzing

Berreta Futura · 2026-12-01 · GUIDE · Andreas Zeller, Michał Zalewski, John Regehr

[Article](https://berreta.franleplant.com/025/fuzzing/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [The idea](https://berreta.franleplant.com/025/fuzzing/#section-the-idea)
- [How coverage steers the search](https://berreta.franleplant.com/025/fuzzing/#section-how-coverage-steers-the-search)
- [What counts as a failure](https://berreta.franleplant.com/025/fuzzing/#section-what-counts-as-a-failure)
- [Green about what](https://berreta.franleplant.com/025/fuzzing/#section-green-about-what)
- [Where it shines and where it stalls](https://berreta.franleplant.com/025/fuzzing/#section-where-it-shines-and-where-it-stalls)
- [The harness](https://berreta.franleplant.com/025/fuzzing/#section-the-harness)
- [Harnesses written by machines](https://berreta.franleplant.com/025/fuzzing/#section-harnesses-written-by-machines)
- [When to reach for it](https://berreta.franleplant.com/025/fuzzing/#section-when-to-reach-for-it)

Fuzzing means throwing huge numbers of generated inputs at a program and watching for something to break. Modern fuzzers do not guess blindly. They take inputs that worked, change them slightly, keep any change that makes the program run code it has not run before, and repeat millions of times. The method needs almost no specification and is very good at finding crashes in code that reads untrusted data, such as parsers, decoders and network handlers. It is much worse at noticing a program that returns a wrong answer without crashing. It also needs a small piece of glue code, called a harness, to connect it to the program. Google has had large language models write those harnesses since 2023. With them it has found vulnerabilities in projects that had already been fuzzed for hundreds of thousands of hours.

## The idea

A fuzzer is a program that produces inputs for another program. In its simplest form it produces random characters, such as `'!7#%"*#0=)$;%6*;>638:*>80"=</>(/*:-('`, and passes them to a program that expects a date, an email address or an arithmetic expression. *The Fuzzing Book* by Zeller and colleagues writes one in a few lines of Python.

The technique began with an accident. On a stormy night in the autumn of 1988, Barton Miller was connected to his university computer over a 1200-baud phone line. Noise on the line corrupted the characters, and the UNIX commands receiving them crashed. He turned this into a student assignment: build a generator of random characters and use it against as many UNIX utilities as possible. In the 1990 paper that followed, about a third of the utilities crashed, hung or otherwise failed.

Random input alone soon runs out. *The Fuzzing Book* fed 100 random strings to the calculator `bc`, and only 9 ran without an error message. Imagine every possible input as a library of books. Nearly all of them are gibberish, and the few that parse sit far apart on shelves no one visits. A blind fuzzer pulls books at random. To reach the code behind the parser, it needs a sense of direction.

## How coverage steers the search

That sense of direction comes from coverage, a record of which parts of the program ran for a given input. American Fuzzy Lop (AFL) adds a small instruction at each branch point when the program is compiled. During a run, that instruction counts each *edge* in a 64 kB shared map. An edge is a jump from one block of code to the next. Because AFL records edges and not just blocks, it can tell apart two runs that visit the same blocks in a different order.

The loop works like this. AFL takes an input from its queue and mutates it. It flips bits, adds and subtracts small numbers, inserts awkward values such as 0 or the largest integer, deletes and inserts bytes, and splices two inputs together. Then it runs the result. If the run produced an edge never seen before, the input joins the queue as a parent for future mutations. The same happens if an edge's hit count moved into a new range (1, 2, 3, 4–7, 8–15 and so on, up to 128+). Otherwise the input is discarded.

Over time the queue becomes a collection of inputs that each did something new, usually between 1,000 and 10,000 of them. The fuzzer learns the shape of the input format without being told it.

## What counts as a failure

A fuzzer finds only the failures something is watching for. The default watcher is the operating system, which notices a crash or a hang. Everything else has to be added on purpose.

**Sanitizers** are compiler options that insert runtime checks into the program. AddressSanitizer, for example, catches reads and writes outside the memory a program owns, and typically makes the program run about twice as slowly. Heartbleed was an OpenSSL bug that let attackers read server memory, which could hold private keys. Researchers at Codenomicon and at Google found it by compiling OpenSSL with a memory sanitizer and flooding it with fuzzed input. Without such a check, no one would notice that the memory had been read.

**Assertions** are checks the programmer writes into the code: this pointer is not null, this tree is still balanced. Each one is another way for a fuzzed input to fail.

**Oracles** are any means of deciding whether an output is correct. John Regehr's essay "Write Fuzzable Code" lists several that need no full specification:

- *Round trips:* parse then print, or compress then decompress, should return the original.
- *Differential:* two implementations, or two modes of one, should agree.
- *Metamorphic:* a change that should not affect meaning, such as adding parentheses around an expression, should not affect the result.
- *Resource:* an input should not use unreasonable time or memory.

Regehr writes that strong oracles "are worth their weight in gold". They tend to find application-level logic errors, and not only lower-level bugs such as array bounds violations.

## Green about what

A campaign that finds nothing tells you something narrow. The inputs this fuzzer generated, in this time, through this harness, triggered no crash, hang, sanitizer report or enabled assertion. That says nothing about whether the answers are correct, unless an oracle checks them, and nothing about code the fuzzer never reached. Reaching code is not enough either. Google's OSS-Fuzz team found a new bug in cJSON inside a function that an existing harness already exercised. The team notes that line coverage does not guarantee a function is free of bugs, since different flags and configurations trigger different behaviour.

## Where it shines and where it stalls

Fuzzing is strongest where untrusted bytes enter a program: file parsers, image and video decoders, protocol handlers, deserialisers. It needs almost no specification and runs unattended. Every crash comes with an input that reproduces it.

It stalls in predictable places:

- **Checksums.** A mutation almost always breaks the checksum, so the program rejects the input early. Regehr suggests turning off checksum validation in fuzzing builds, or repairing the checksum after each mutation.
- **Strict validity rules.** Blind mutation of a program in a strongly typed language rarely yields another valid program, so a compiler's deeper stages are seldom reached. The remedies are mutators that respect the format, or *structure-aware fuzzing*, which translates the fuzzer's raw bytes into something shaped like valid input.
- **Deep logic.** A wrong tax calculation or a bad access-control decision does not crash. Unless an oracle checks the result, the fuzzer passes over it.

## The harness

The **harness**, also called a *fuzz target*, is the small function that receives the fuzzer's bytes and calls the code under test. Here is one for libFuzzer, a coverage-guided fuzzer that ships with the Clang compiler:

```c
int LLVMFuzzerTestOneInput(const uint8_t *data, size_t size) {
    struct image *img = parse_image(data, size);
    if (img) free_image(img);
    return 0;
}
```

It looks trivial. The hard part is choosing which functions to call, in what order and with which flags, and that is where most of the human effort goes.

## Harnesses written by machines

Google's OSS-Fuzz team handed that effort to language models. In a November 2024 post, Oliver Chang, Dongge Liu and Jonathan Metzman describe the steps they automated, in the order a developer would follow them:

- draft a harness;
- fix compile errors;
- run it briefly and fix mistakes that cause immediate crashes;
- run it longer and triage the crashes;
- fix the bugs.

Models then handled the first four steps. The fifth was still to come.

They report that the models raised coverage in 272 C/C++ projects, up from 160, adding more than 370,000 lines of newly covered code. They also found 26 new vulnerabilities in projects that already had hundreds of thousands of hours of fuzzing. One was CVE-2024-9143 in OpenSSL, reported on 16 September 2024 and fixed on 16 October. As far as the team can tell, it had likely been present for two decades and could not have been found with the existing human-written harnesses. Triage still matters. In one example the model correctly judged that a crash was a bug in its own harness, not in the project.

## When to reach for it

Use fuzzing in three cases: when code parses, decodes or deserialises anything you did not produce yourself; when it is written in a memory-unsafe language; or when a round-trip or differential check can turn wrong answers into failures. Pair it with sanitizers and assertions every time. Ask an agent to write the harness, then read what it calls and what it checks, because that defines what a clean run means. Do not rely on fuzzing alone for business logic that has no oracle, or for properties that must hold for every input. Those need the techniques further along in this issue.

## Original sources

- [Fuzzing: Breaking Things with Random Inputs - The Fuzzing Book](https://www.fuzzingbook.org/html/Fuzzer.html) · 2024-11-09
- [Write Fuzzable Code – Embedded in Academia](https://blog.regehr.org/archives/1687) · 2019-08-19
- [Technical "whitepaper" for afl-fuzz](https://lcamtuf.coredump.cx/afl/technical_details.txt)
- [Leveling Up Fuzzing: Finding more vulnerabilities with AI](https://security.googleblog.com/2024/11/leveling-up-fuzzing-finding-more.html) · 2024-11-20
