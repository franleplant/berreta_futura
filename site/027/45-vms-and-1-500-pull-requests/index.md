# 45 VMs and 1,500 Pull Requests

Berreta Futura · 2026-12-06 · ARTICLE · Zoë

[Article](https://berreta.franleplant.com/027/45-vms-and-1-500-pull-requests/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

- [The factory](https://berreta.franleplant.com/027/45-vms-and-1-500-pull-requests/#section-the-factory)
- [Why exe](https://berreta.franleplant.com/027/45-vms-and-1-500-pull-requests/#section-why-exe)
- [The team](https://berreta.franleplant.com/027/45-vms-and-1-500-pull-requests/#section-the-team)

Robert Douglass realized many of the problems slowing Spec Kitty's launch were his fault: he'd architected the product, and "probably shouldn't have been." Rather than pull the team off the launch, he built a software factory on exe, alone and in the background. Within two days the new architecture had caught up with the team's existing build, and it ran better. In the first week, 45 VMs closed 1,500 pull requests. It cost five figures in tokens. "But we got our product done."

## The factory

Douglass specced everything in GitHub issues and turned the factory loose. "Every VM had a role, and every VM got a task from a dispatcher," he says. One machine implemented a ticket, another reviewed it, another merged it, another curated the backlog. The machines woke when there was work and shut down when it was done.

The work was spread across several AI providers, with different models for different tasks, to keep costs low. Once it was running, "nobody had to touch it. It just ran."

## Why exe

Douglass has long built hosting platforms, so he recognized exe's challenges at once. "I was in love immediately," he says. Spec Kitty had been on Fly.io and AWS. What won him over was that exe VMs come ready to run Claude Code, Codex, or Hermes, and built-in integrations connect them to GitHub and other services without ever handing the agents the keys.

## The team

Most of the team never touches exe. They work in Slack and GitHub, where a Hermes agent called Sky Kitty listens to conversations, curates tickets, and manages the factory. "I believe that we've seen the future of work in what we're doing," Douglass says.

## Original sources

- [45 VMs and 1,500 Pull Requests](https://blog.exe.dev/45-vms-and-1-500-pull-requests) · 2026-12-03
