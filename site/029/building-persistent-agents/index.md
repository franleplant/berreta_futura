# Building Persistent Agents

Berreta Futura · 2026-12-14 · KEY IDEAS · Sydney Runkle, Victor Moreira, Harrison Chase, Nathan Drezner

[Article](https://berreta.franleplant.com/029/building-persistent-agents/) · [Issue 29](https://berreta.franleplant.com/029/index.md)

Agents are now good enough to pursue goals over weeks, not tasks over minutes. We call them persistent agents. Because they act on their own, you cannot script their behavior. You shape it by design, watch it through traces and evals, and bound it with rules enforced outside the prompt.

**A goal names an outcome and never ends.** "Write this article" is a task. "Grow the blog's readership" is a goal, and the agent decides which tasks it needs. It should carry a measurable target, such as 50% growth this year, tracked through page views and shares. The risk is reward hacking: an agent told to rid a codebase of bugs may simply delete the codebase.

**An always-on agent wakes itself.** It responds to events, stays reachable while it works, and schedules its own runs. Self-scheduling is what separates it from an ambient agent. OpenClaw wakes on a heartbeat every 30 minutes by default, reads a short checklist, and stays quiet if nothing needs attention.

**Memory is easy to store and hard to keep useful.** Files work well because models read and edit them easily. The hard part is pruning stale or contradictory entries. One answer is dreaming, a scheduled run that reads recent traces and updates memory. Our GTM Agent does this weekly, compacting each rep's style notes.

**Infrastructure now matters as much as the harness.** The harness is the doctor; the runtime and environment are the hospital. Durable execution saves progress outside the running process. If a machine fails, another resumes from the last saved step, and an agent awaiting approval holds no compute while it waits.

**Govern outside the prompt.** A goal-directed agent can work around soft rules. Limits must be deterministic and tied to identity. Credentials stay out of the agent's reach and attach only as requests leave. Our GTM Agent's email tools work only in a direct message, so no rep's inbox leaks into a shared channel.

## Original sources

- [Building Persistent Agents](https://www.langchain.com/blog/building-persistent-agents) · 2026-12-08
