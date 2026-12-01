---
source_ids:
- fuzzing-breaking-things-with-random-inputs-the-f-cc5f5453
- write-fuzzable-code-embedded-in-academia-ec072d1a
- technical-whitepaper-for-afl-fuzz-05fec113
- leveling-up-fuzzing-finding-more-vulnerabilities-7f3556e7
content_mode: guide
label: GUIDE
---

A fuzzer feeds a program huge numbers of random or mutated inputs and watches for crashes, hangs, and failed checks. Modern fuzzers measure which parts of the code each input reaches and keep the inputs that reach somewhere new, so the search drifts toward unexplored code. Fuzzing needs almost no specification and excels at code that reads untrusted input, such as parsers, decoders, and network handlers. It finds crashes far more easily than wrong answers, it needs a small piece of glue code called a harness, and it rarely gets deep into business logic. Language models now write many of those harnesses, and in 2024 Google reported 26 new vulnerabilities found that way, one of them in OpenSSL. A clean fuzzing run means only this: none of the inputs tried in the time given tripped any check that was switched on.

## What fuzzing is

*Fuzzing* is automated testing with inputs nobody chose by hand. You point a generator at a program, run it millions of times, and look for failures.

The idea began with an accident. In the autumn of 1988, Barton Miller was dialled into his university computer over a 1200-baud phone line during a thunderstorm. Line noise garbled the input, and UNIX commands at either end crashed. He turned this into an assignment for his students: build a generator of random characters and "use it to attack as many UNIX utilities as possible, with the goal of trying to break them." Miller coined "fuzz" for such random, unstructured data. When the students ran their fuzzers, about a third of the utilities crashed, hung, or otherwise failed.

The first fuzzer was this crude. In Python it is a few lines:

```python
def fuzzer(max_length=100, char_start=32, char_range=32):
    n = random.randrange(0, max_length + 1)
    return "".join(chr(random.randrange(char_start, char_start + char_range))
                   for _ in range(n))
```

The space of possible inputs is a library in which every string of every length sits somewhere on a shelf. A blind fuzzer wanders that library at random. Most of what it pulls down is gibberish that the program rejects at once. When Zeller and colleagues ran random strings into the `bc` calculator in *The Fuzzing Book*, 91 of 100 runs ended in an error message, almost all of them "parse error" or "illegal character."

## How coverage steers the search

The leap from Miller's generator to modern tools is *coverage guidance*: the fuzzer watches which code each input exercises and uses that to decide what to try next. American Fuzzy Lop (AFL), by Michał Zalewski, made this practical.

AFL compiles the target with a little extra code at every branch:

```
cur_location = <COMPILE_TIME_RANDOM>;
shared_mem[cur_location ^ prev_location]++;
prev_location = cur_location >> 1;
```

Each cell of a 64 kB shared table counts how often one particular jump, from one block of code to another, was taken. Such a jump is called an *edge*. After each run, AFL compares the table with everything it has seen before. If an input produced a new edge, or moved an edge's hit count into a new bucket (1, 2, 3, 4–7, 8–15, and so on), AFL saves it to a *queue* of interesting inputs. It then *mutates* queued inputs, flipping bits, adding small numbers, inserting values like 0 or INT_MAX, and splicing files together, and the cycle repeats. Inputs that teach it nothing are thrown away. Inputs that run too slowly are cut off; the default timeout is five times the calibrated speed, rounded up to 20 ms.

The result is an evolutionary search that keeps every foothold it gains. On GNU patch seeded with a dummy text file, AFL's whitepaper reports that one pass of blind fuzzing reached 182 blocks of code, while the AFL model reached 1,765. The same mechanism lets AFL discover keywords: if flipping a run of bytes consistently changes the path, those bytes are probably compared against a fixed value in the code, and AFL adds them to a dictionary of tokens to reuse.

## The oracle decides what counts as a bug

An *oracle* is whatever decides whether a run failed. By default, a fuzzer's only oracle is the operating system noticing a crash. John Regehr's advice is to do much better.

*Assertions* are checks written into the code that stop the program if a stated condition is false. *Sanitizers* are compiler options that insert such checks automatically. AddressSanitizer, for example, catches reads and writes outside allocated memory, at a typical cost of about twice the run time, according to *The Fuzzing Book*. Heartbleed, the OpenSSL bug that leaked private keys from server memory, was found when researchers at Codenomicon and Google compiled OpenSSL with a memory sanitizer and fed it fuzzed commands.

Beyond these, Regehr lists stronger oracles:

- **Function-inverse pairs:** parse then print, compress then decompress. Does the round trip return the original?
- **Differential:** do two implementations, or two modes of one, agree?
- **Metamorphic:** does a meaning-preserving change, such as adding parentheses to an expression, leave the behaviour unchanged?
- **Resource:** does the input consume reasonable time and memory?
- **Domain-specific:** is a lossily compressed image still close enough to the original?

In his words, "Strong oracles are worth their weight in gold, since they tend to find application-level logic errors rather than the lower-level bugs that are typically caught by looking for things like array bounds violations." A fuzzer can only find what someone taught the program to notice.

## A small harness

A *harness*, or *fuzz target*, is the function that takes the fuzzer's bytes and passes them to the code under test. Here is an illustrative one in the libFuzzer style for a hypothetical config parser, with a round-trip oracle:

```c
int LLVMFuzzerTestOneInput(const uint8_t *data, size_t size) {
    Config *c = config_parse(data, size);
    if (c == NULL) return 0;              // rejecting bad input is fine
    char *text = config_print(c);
    Config *c2 = config_parse((const uint8_t *)text, strlen(text));
    assert(c2 != NULL && config_equal(c, c2));  // round trip must hold
    config_free(c); config_free(c2); free(text);
    return 0;
}
```

Without the `assert`, this harness finds only crashes and memory errors. With it, the harness also finds a printer and parser that disagree with each other, which is a wrong answer and not a crash.

## What it is good at

**Untrusted input.** Most bugs that fuzzers find, *The Fuzzing Book* concludes, come from errors in input processing. The classic kinds are buffer overflows, missing checks for end of input that turn into infinite loops, and "rogue numbers," such as a size field read from input and passed straight to `malloc`.

**Little up-front specification.** A crash oracle needs no spec at all. You can start with a harness and a sanitizer and add stronger checks later.

**Bugs people never think to test.** Code that has been reviewed and unit-tested for years still falls to fuzzing, because no one writes a test for a 4,000-digit identifier.

## What it is bad at

**Wrong answers.** Unless an oracle checks the output, a program that returns 5 for 2 + 2 passes. Leaks inside valid memory pass too. *The Fuzzing Book*'s Heartbleed simulation returns secrets that lie within array bounds, so an address sanitizer would not trigger.

**Hard validity constraints.** A checksum in the input defeats a mutation fuzzer, because almost every mutation breaks it. Regehr calls this a "fuzzer blocker." A strongly typed language or a complex protocol has the same effect: mutated inputs rarely survive the first check, and the deep code is never reached.

**Deep logic and state.** Embedded interpreters hide program paths inside data the fuzzer cannot see. Code reached only after many valid steps is reached rarely. The Google team also warns that line coverage is "not a guarantee that a function is free of bugs," since different flags and configurations reach different states through the same lines.

**Running it.** Someone must write the harness and keep it building. Fuzzing is also dangerous on programs that can touch the system. *The Fuzzing Book* computes that a random string fed to `rm -fr` has roughly a 0.19% chance of starting with `/` or `.` followed by a space. Run fuzzers in a container you can reset.

## Making code fuzzable

Regehr argues that developers should write code that fuzzes well, and much of his advice is ordinary good engineering:

- **Be deterministic.** Let tests set the clock, the core count, and anything else the program asks the OS.
- **Make state easy to reset**, so one process can test many inputs in a row (AFL's "persistent mode").
- **Provide a fuzzing build** with checksums, crypto, compression, and slow logging switched off.
- **Expose internal components**, such as an allocator or hash table, to direct fuzzing. In his words, "There is a strong synergy between unit testing and fuzzing."
- **Fuzz both sanitized and unsanitized builds.** In one of his runs, AFL covered noticeably less of a UBSan build within the same time limit.

## When to reach for it

Reach for fuzzing when code parses files, packets, or anything a stranger can send; when it is written in C or C++; and when a crash or memory error would be a security problem. Reach for it also when you have a natural round trip or a second implementation to compare against, because then you get logic checks almost free. Do not expect it to establish that business rules are right, or to explore a long protocol without help. For those, a model or a proof does more.

## Harnesses written by models

The scarce resource in fuzzing has long been harnesses, since each one is hand-written glue. In November 2024, Google's OSS-Fuzz team reported that language models now carry out the first four steps of a developer's workflow: drafting a target, fixing compile errors, fixing obvious runtime mistakes, and triaging crashes. Fixing the vulnerabilities themselves is not yet automated.

Their reported results: added coverage in 272 C/C++ projects, up from 160, totalling more than 370,000 lines, and 26 new vulnerabilities in projects that had already received hundreds of thousands of hours of fuzzing. One was CVE-2024-9143 in OpenSSL, which, "as far as we can tell," had likely been present for two decades and "wouldn't have been discoverable with existing fuzz targets written by humans." In cJSON, an AI-written target found a new bug in a function that already had a human-written harness.

Triage still needs care. One of the team's examples shows a model correctly concluding that a crash was a bug in the harness rather than in the project. Their stated goal is to reach the point where reports need no human review, and they say they are not there yet.

For anyone directing an agent, the useful request is specific: a harness for a named entry point, built with sanitizers, with a round-trip or differential assertion where one exists, plus a seed corpus of real inputs. Then read what the harness actually checks.

## What a green run means

A fuzzing campaign that finds nothing tells you that, for the inputs it generated, within the time it ran, through the harness it used, no enabled oracle fired. It says nothing about inputs the mutations never reached, code behind a checksum or interpreter, or wrong outputs no assertion examined. Regehr's warning applies all the same: "if you don't fuzz your code, someone else will."
