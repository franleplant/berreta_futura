# 45 VMs and 1,500 Pull Requests

By Zoë · exe Blog · December 3, 2026

How Spec Kitty built a software factory on exe.

A few months into building [Spec Kitty’s](https://spec-kitty.ai/) flagship product, Robert Douglass realized that many of the problems his team was running into were his fault.

“I was the architect of Team Kitty,” he says, a bit ruefully. “I probably shouldn’t have been.”

Spec Kitty helps people adopt agentic coding practices “without causing chaos,” according to Douglass. But as the team raced toward launch, his early decisions were causing all kinds of chaos of their own. Rather than pull everyone off the launch to rebuild the architecture from scratch, Douglass set up a software factory on exe.

“I actually did this as a solo effort in the background,” he says. “I set up a software factory, I specced out everything in GitHub issues, and then turned the software factory loose. Within two days, I’d implemented enough of the new architecture that I felt confident to demonstrate it to my team.” The new version had caught up with the team's existing build—and it ran better.

The setup was simple: a fleet of virtual machines, each running its own agent with its own job. “Every VM had a role, and every VM got a task from a dispatcher, and then it would pull a ticket from GitHub and implement it, and another one would review it, and then another one would merge it, and then another one would curate the backlog,” Douglass says. The machines spun up when there was work to be done and shut down when they’d completed their tasks. “We actually closed 1,500 pull requests in the first week of doing that with 45 VMs running,” he says.

The factory spreads its work across several AI providers and uses different models for different tasks to keep costs low. “We did spend five figures on tokens in the end,” he says. “But we got our product done.” Once the factory was up and running, "nobody had to touch it,” he adds. “It just ran.”

Douglass has a long history of building hosting platforms, so when he first came across exe, he knew exactly what he was looking at. “I was in love immediately because I recognized all of the challenges that are in that space,” he says. Spec Kitty had been using Fly.io and AWS. What won him over was that exe VMs come ready to run Claude Code, Codex, or Hermes. Built-in integrations connect them to GitHub and other services, without ever handing the agents the keys.

Most of the Spec Kitty team never touches exe directly. They work through Slack and GitHub, where a Hermes agent called Sky Kitty listens in on conversations, curates tickets, and manages the factory. “I believe that we’ve seen the future of work in what we're doing,” Douglass says.

He tells us: “I was just flabbergasted that you’re a startup and you got everything right the first time.”

We couldn’t have said it better ourselves ;)

*This article was originally published as an [exe newsletter](https://blog.exe.dev/newsletter).*
