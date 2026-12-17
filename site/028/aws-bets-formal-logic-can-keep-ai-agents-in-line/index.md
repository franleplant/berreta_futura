# AWS Bets Formal Logic Can Keep AI Agents in Line

Berreta Futura · 2026-12-06 · ARTICLE · Edd Gent

[Article](https://berreta.franleplant.com/028/aws-bets-formal-logic-can-keep-ai-agents-in-line/) · [Issue 28](https://berreta.franleplant.com/028/index.md)

- [The problem](https://berreta.franleplant.com/028/aws-bets-formal-logic-can-keep-ai-agents-in-line/#section-the-problem)
- [How Greenlight works](https://berreta.franleplant.com/028/aws-bets-formal-logic-can-keep-ai-agents-in-line/#section-how-greenlight-works)
- [Where it may fall short](https://berreta.franleplant.com/028/aws-bets-formal-logic-can-keep-ai-agents-in-line/#section-where-it-may-fall-short)

AI agents are powered by probabilistic models, and there’s no reliable way to stop them from misbehaving. Amazon Web Services is unveiling Greenlight, a tool that turns developers’ plain-English rules into mathematically verifiable policies that agents can’t break. A formal-methods researcher warns that translation errors remain possible and that a proof can’t show the rules themselves are right. He still thinks making formal methods accessible to nonexperts could be “super impactful.”

## The problem

An LLM’s output can vary from run to run. Companies typically constrain agents’ actions or require a human to approve critical steps, which adds friction and “allow fatigue,” says Cami Novelli-Killeen, director of product management for neurosymbolic AI at AWS.

Formal methods define mathematically what software should do and prove it complies. Writing those rules has traditionally required expert mathematicians.

## How Greenlight works

Agents run in Strands Box, a sandbox AWS released in October. It intercepts every action that affects the outside world, such as calling an API or writing a file, and approves or denies it. It denies by default; users “poke holes in the box” with policies.

Those policies are written in Dogwood, a language AWS launched in August. It uses first-order temporal logic, which handles how things change over time. Marc Brooker, vice president and distinguished engineer at AWS, gives an example: an agent holding your credit card shouldn’t spend more than $1,000 a month. “It has to remember how much it’s spent so far and...it has to know what a month is.”

Greenlight is a plug-in for coding assistants such as Claude Code, Codex, and Kiro. It:

- Reads the agent’s documentation and logs to infer its job.
- Proposes policies in natural language and writes Dogwood versions in the background.
- Converts them to Lean, where proprietary automated reasoning engines check how rules interact with each other and the agent’s tools to spot loopholes.
- Compiles approved policies to SQL and checks every attempted action, typically adding tens of milliseconds to a tool call.

Each decision can come with an auditable proof. Translating natural language into formal languages has gone “from almost intractable to very, very tractable” over five years, Brooker says.

## Where it may fall short

André Platzer of Karlsruhe Institute of Technology, paraphrasing Alan Perlis, notes there is “no formal way to go from the informal to the formal.” Formal methods also prove only that an action obeys the specification, not that the specification captures the desired behavior. “There’s a difference between ‘Did I build the right thing’ [and] ‘Did I build the thing right,’” he says. “Ultimately, you need to answer both.” Even so, he thinks the tool could be “super impactful” even if the results aren’t airtight.

Novelli-Killeen concedes it is not a “one and done” solution. A replay feature lets users run previous agent sessions against new policies.

Jason Andersen of Moor Insights & Strategy, who was briefed ahead of launch, contrasts it with today’s most popular approach: multiple LLMs vetting an agent’s output, which is expensive and amounts to one probabilistic model assessing another. “It’s two different methodologies of evaluation versus two of the same,” he says. He thinks it’s likely to prove most valuable for critical business processes, especially in finance and medicine.

## Original sources

- [AWS Bets Formal Logic Can Keep AI Agents in Line](https://spectrum.ieee.org/aws-greenlight-formal-logic-agents) · 2026-12-01
