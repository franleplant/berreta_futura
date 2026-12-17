# The Last Human Release of SQLite

Berreta Futura · 2026-12-14 · KEY IDEAS · Bruce Li

[Article](https://berreta.franleplant.com/030/the-last-human-release-of-sqlite/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

SQLite was built to last until 2050, and that slow, deliberate work is what lets a tiny team withstand the current flood of machine-written bug reports. A year spent proving every logical path now pays out when twenty reports arrive a day.

**SQLite exists because a server can fail.** It grew out of damage-control software for a Navy destroyer, where a downed database server meant the crew could not learn which valves to close. Hipp's answer was a library that reads an ordinary file, with nothing in between to fail.

**The code is free, but maintaining it is not.** SQLite is in the public domain. Hipp's company lives on support contracts, consortium memberships and a Warranty of Title, with no venture capital. "Free as in puppies," he says.

**Every feature is a mortgage until 2050.** In 2010 Airbus asked him to support SQLite for an airframe's 40-year life, and he agreed. Each addition must now be worth maintaining and testing every day for decades, so the answer is usually no.

**Exhaustive testing replaces an army of reviewers.** Reaching 100% MC/DC coverage took "a year of 60 hour weeks," and afterward the Android bug reports stopped. About 156,000 lines of C are checked by about 92 million lines of tests and scripts. A full run takes about thirty seconds, and Hipp's impression is that this lets him fix one bug without introducing three more.

**AI is the steam drill, and it needs a hand on it.** Since October, AI-generated reports have come in by the dozens. The team now clears about twenty bugs a day with tightly supervised agents. "We tried letting them run open-loop; that did not work out well." Hipp says version 3.54.1 was the last release written entirely by humans. A machine may soon write a better SQLite, he thinks, but he won't predict when.

## Original sources

- [The Last Human Release of SQLite](https://hackernoon.com/the-last-human-release-of-sqlite) · 2026-12-04
