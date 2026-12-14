---
source_ids:
- tla-s-sudden-rise-to-stardom-3c37a7e7
content_mode: article
label: ARTICLE
---

It only took 30+ years for TLA+ to become an overnight success. Two years ago, a veteran systems builder joked about the TLA+ conference "for all the 10 people who attended it," and he was right. Then 2026 happened. Engineers now ship large amounts of AI-generated code they did not write or even review carefully, and formal specifications are needed to check it. At the same time, AI models can now apply formal methods fluently, which removed the cost of entry. TLA+ climbed from 208th to 89th place in GitHub language popularity over the last year. The CEO of Shopify talked about it on a podcast meant for a general audience. I predict the tooling will keep getting stronger.

## Our niche band

At HPTS'24 the joke about the 10 attendees got a laugh, and we moved on. Except I hadn't moved on; I have returned to that conversation in my mind time and again over the last two years.

People knew TLA+ helped. Amazon had written about it in 2014 and 2015. Still, it always came as a tool of last resort. My theory is that there had to be a pain threshold: the pain of the problem had to exceed the pain of learning and using TLA+, like activation energy in chemistry. Below that threshold nothing happens, no matter how useful the tool is. Markus Kuppe made stickers reading <>[] TLA+ (eventually always TLA+). The way I saw people actually use it was []<> TLA+, always eventually.

Syntax was part of the activation energy, alright. But I think a big part was that TLA+ was far removed from the code. I came to think of design exploration as its primary strength, and many engineers didn't need to do serious design except every couple of years. TLA+ was not part of anyone's CI/CD process. So although many people across the industry used it all along, that use went hidden.

## All of this changed in 2026

The value of formal methods went up because of AI-generated code; the cost went down because AI models can apply them. LLMs reduced the learning and using effort so low that we see a lot of TLA+ adoption. This is exactly what a catalyzer would bring.

- Two months ago, Boris Cherny, the creator of Claude Code, described using TLA+ to find hidden bugs and race conditions.
- Our MongoDB TLA+ workshop this May had, again, not much attendance. But the conversion rate was an order of magnitude greater than the first workshop's. Almost all attendees got started with modeling, and almost all of those modeled part of an actual work project on the very first day they had ever seen TLA+. Your LLM takes care of most of the modeling, but you should still have the mechanical sympathy to understand what is going on.
- The gap between model and code changed too. [Specular](https://github.com/specular-org/Specular), a free open-source project partially funded by the TLA+ Foundation, provides push-button model-checking of code. Many people use it, and it is integrated into CI/CD pipelines in many places.

## What now

Lamport was using TLA+ in the 90s without even a model checker, and was still getting value out of it. The value was in the specification language itself. This is why I predict TLA+ tooling will keep getting stronger: the model checker, Specular, and now the LLMs are all built on a specification core whose semantics are already "the right thing to do," and each new tool inherits that strength.

The TLA+ 2027 conference, colocated with the Antithesis Bugbash in April, will be announced soon. I hope it is going to be crowded.

One favor. TLA+ has been widely used for years, sort of unseen, and it should not be hidden. We're updating the TLA+ Foundation's Industrial Use page. If you have ever used TLA+ to improve real systems, please fill out the [survey](https://forms.gle/LdrirQCKLNMxGMdE8) and share it.
