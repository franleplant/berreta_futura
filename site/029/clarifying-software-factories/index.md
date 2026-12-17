# Clarifying Software Factories

Berreta Futura · 2026-12-14 · KEY IDEAS · Logan Thorneloe

[Article](https://berreta.franleplant.com/029/clarifying-software-factories/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

AI will write all code; that is inevitable. A software factory exists to make sure good engineering survives it. LLMs tend to write code that adds debt, so the factory feeds them what engineers have learned about preventing it. A factory that produces more slop is a bad one.

**The factory holds everything the agent needs, loaded only when needed.** That means skills, workflows, tools, sources and artifacts. Skills should be short, separate and progressively disclosed so they don't fill the agent's context. From my experience, most engineering factories require a lot of skills to cover different workstreams, codebases and applications.

**Workflows fix the repeatable work.** Agents find good ways through recurring tasks as you give them feedback. Writing those down keeps the benefit of non-deterministic problem solving and removes unchecked non-determinism from settled, repeatable steps.

**Artifacts carry intent, and the agent must not spoil them.** Documents and tickets capture why the code exists, which guards against intent debt. The agent needs instructions on how to create and edit them. Sloppy code is easy to fix; sloppy artifacts are hard to sift and lose information the work depends on.

**The factory must improve itself, by pruning as well as adding.** Use reveals missing context, and new models expose new flaws. Guardrails written for an older model's quirks can linger, fill context and hold a newer model back. In personal factories, I have the agent review the conversation after a change and suggest improvements. It must be told it doesn't have to change anything; without that rule, I've gotten a lot of nonsensical suggestions.

**The social contract stays the same.** The author still owns the code, makes it ready for review and ensures each change is necessary. The burden must not shift to the reviewer. The factory should help with review, though in my experience that has been much harder than getting it to write code.

## Original sources

- [Clarifying Software Factories](https://x.com/loganthorneloe/article/2130057165511827842) · 2026-12-07
