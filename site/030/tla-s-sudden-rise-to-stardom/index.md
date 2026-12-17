# TLA+’s sudden rise to stardom

Berreta Futura · 2026-12-14 · KEY IDEAS · Murat Demirbas

[Article](https://berreta.franleplant.com/030/tla-s-sudden-rise-to-stardom/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

TLA+ spent thirty years as a tool engineers reached for only in desperation. In 2026 that changed. AI-generated code raised the value of formal specifications, and LLMs cut the cost of writing them. The activation energy has dropped, and adoption has followed.

**TLA+ was always useful but rarely used.** Engineers who tried it swore by it, yet it stayed a tool of last resort. At HPTS'24 a veteran joked about the TLA+ conference "for all the 10 people who attended it." He was right.

**The barrier was a pain threshold.** The pain of the problem had to exceed the pain of learning and using TLA+. Syntax was part of it. The bigger part was distance from code. Most engineers did serious design only every couple of years, and TLA+ was in nobody's CI/CD, so they came back to it only when desperate.

**Design exploration is its main strength.** Design bugs are the hardest and costliest to fix. Model the design first, check it exhaustively against corner cases, concurrency, and failures, and you catch those bugs early. A solid spec also makes later coding bugs easier to find.

**2026 cut the cost and raised the value.** Engineers now ship AI-generated code they did not write or carefully review, and specs are needed to check it. LLMs now apply formal methods fluently. TLA+ climbed from 208th to 89th in GitHub language popularity in a year. At our MongoDB workshop in May, attendance was still small, but conversion was an order of magnitude higher than at the first workshop. Almost everyone modeled part of a real work project on day one.

**The tooling story is just beginning.** Specular now offers push-button model checking of code and runs in CI/CD pipelines in many places. Lamport got value from TLA+ in the 90s without a model checker, because the value lives in the specification language. I predict the tooling will keep getting stronger, since each new tool inherits a core whose semantics are already right.

## Original sources

- [TLA+'s sudden rise to stardom](https://muratbuffalo.blogspot.com/2026/12/tlas-sudden-rise-to-stardom.html) · 2026-12-06
