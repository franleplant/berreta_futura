---
source_ids:
- the-last-human-release-of-sqlite-f64db417
content_mode: article
label: ARTICLE
---

Since the middle of October, bug reports have poured into SQLite, the most widely deployed database engine in the world, and most of them weren't written by a person. D. Richard Hipp, who has promised to support SQLite until 2050, tells me version 3.54.1 "was 100% human written. That will be the last release like that." His team now fixes bugs with AI agents, tightly supervised. What lets three active developers keep up is work done long ago: a year of sixty-hour weeks building tests that cover every logical path, so a full regression run takes about thirty seconds. Without that, he says, keeping up would be impossible. He's beginning to think the lines will hold. He isn't sure.

## The flood

Some days there are ten reports, some days twenty, on a couple of days this autumn more than forty. His team used to handle three or four a day. Most are "trivial little things that a human would never hit," and many aren't bugs at all. "But regardless of whether they're true or false, they still have to be analyzed and classified and dealt with, and it takes time."

"I feel like the past few months I've been at battle," he says. "… The orc hordes are at the gate; I have to hold the line."

He has been programming for more than fifty years. "It's still basically been the same job all 50 years. But as of three months ago, it's not." He compares himself to John Henry: "The whole LLM AI thing is the steam drill." Where it's going, he won't pretend to know. "Nobody really knows. We're running this experiment together in real time."

## Built not to break

SQLite began in 2000, when Hipp was a contractor on damage-control software for the destroyer USS *Oscar Austin*. The software depended on a database server, and when the server went down, the software wouldn't run. So he made the database a library inside the program, with no server to fail. He put it in the public domain.

The code is free; maintaining it is not. "When somebody gives you code, that's like a free puppy." SQLite is open source, not open contribution. It depends on a C compiler, the standard C library and almost nothing else. Hipp wrote his own parser generator, bug tracker, web server and version control system. SQLite has six committers, and "really three of them are active," he says. "So it is a small team. And that's deliberate."

## The tests

When Android shipped SQLite on millions of devices, "they were getting crashes constantly," Hipp recalled. He committed SQLite to 100% MC/DC, the avionics standard that requires every condition in every decision to be shown to change the outcome on its own. It took "a year of 60 hour weeks." Afterward, he said years ago, "we stopped getting bug reports from Android."

By the project's count, about 156,000 lines of C are checked by about 92 million lines of tests and scripts. Hipp notes "a lot of that 600 lines is data"; counting only procedural test code, the multiple "is probably in the range of double digits."

Postgres, he found, keeps its quality differently: "They just change things very slowly, and they have a huge army of developers looking at every single change." SQLite has "mostly just me and Dan." A small team can't afford an army of reviewers, so it built tests instead.

In 2010 Airbus asked him to support SQLite for the A350's forty-year life. "'Sure, why not?'" Every new feature now has to be worth maintaining and testing until 2050. Usually the honest answer is no.

## The onslaught

SQLite has been cracked before. In 2018 Tencent's Blade Team found the Magellan flaws in FTS3, an old extension kept for compatibility, which exposed Chromium-based browsers. Old code stays alive, and old code is where attackers go looking. Finding Magellan took skilled human researchers. In 2026 the machines look everywhere at once.

Turso, a venture-backed startup that Supabase announced in October it would acquire, is rewriting SQLite in Rust. The SQLite developers' position is that a rewrite "would probably introduce far more bugs than would be fixed."

Hipp's answer is the tests. "I think the fact that we do have 100% MC/DC has helped immensely," he says, calling it his impression, not a study. If all tests pass, "there's a high probability that we didn't introduce three more bugs in the process of fixing that one."

## The steam drill

The tests can't write the fix. Hipp hands reports to agents, which propose a patch and tests, and he pushes back several times before it's right. "We tried letting them run open-loop; that did not work out well." Tightly supervised, "they're very, very helpful." The team now gets through about twenty bugs a day. The agents run only on throwaway cloud servers. "I just don't trust the agents."

"We are operating under the assumption that agentic code is public domain. That's untested legal ground." And: "You cannot tell which part is written by us and which part is written by the agents. If you can tell, then we have not done it right."

He says a prompt may soon produce "a clone of SQLite that is smaller, faster, has fewer bugs," perhaps for a thousand dollars in tokens. "At that point, I think my job is done, right?" Whether he'll keep going until 2050 before that happens, "it's not clear to me." For now, he insists, the agents need a human in the loop. "I could be wrong, and maybe next year I will be."

## Hot water

The fight has cost him. A year ago he ran thirty or thirty-five miles a week; now it's usually more like fifteen. He has told his wife the pace is unsustainable. But the reports are slowing and getting stranger. "Lately I'm beginning to think the lines will hold. … That's not completely settled, but it's looking hopeful."

He grants the Valley's way has merit. "But there's also something to be said for stability, for things that need to last." He wants SQLite to be like hot running water, which nobody thinks about until the heater goes out. "You just want hot water in the morning."
