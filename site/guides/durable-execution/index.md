# Durable execution and actors

How workflows resume after a crash, how actors coordinate shared state and what a long-running AI agent needs to recover.

[Reading guide](https://berreta.franleplant.com/guides/durable-execution/)

## [How does durable execution resume a workflow?](https://berreta.franleplant.com/guides/durable-execution/#steps)

The runtime records enough progress to reconstruct a workflow after its process stops. In Cloudflare Workflows, a completed step has a saved result. A retry can reuse that result and continue with the remaining steps. Pay special attention to a step that changes an external system and then fails before its success is recorded.

- [The definitive guide to Durable Execution](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/) · [Markdown](https://berreta.franleplant.com/028/the-definitive-guide-to-durable-execution/index.md)
- [Cloudflare Workflows in a Nutshell](https://berreta.franleplant.com/007/cloudflare-workflows-in-a-nutshell/) · [Markdown](https://berreta.franleplant.com/007/cloudflare-workflows-in-a-nutshell/index.md)

## [How do actors coordinate access to shared state?](https://berreta.franleplant.com/guides/durable-execution/#actors)

An actor owns a piece of state and receives requests as messages. A chat room is a useful example. Route messages for one room to the same owner and it can decide their order. Durable Objects apply that idea to a service where clients in different places need a consistent view of the same state.

- [The Actor Model in a Nutshell](https://berreta.franleplant.com/006/the-actor-model-in-a-nutshell/) · [Markdown](https://berreta.franleplant.com/006/the-actor-model-in-a-nutshell/index.md)
- [Durable Objects: A New Approach to Stateful Serverless](https://berreta.franleplant.com/006/workers-durable-objects-beta-a-new-approach-to-s/) · [Markdown](https://berreta.franleplant.com/006/workers-durable-objects-beta-a-new-approach-to-s/index.md)

## [What does a long-running agent need to recover?](https://berreta.franleplant.com/guides/durable-execution/#agents)

After a crash, an agent needs to know which model and tool calls already completed. A record of the turn lets it reuse completed work and identify the next step. A separate coordination problem arises when two workers try to resume the same session. Giving each session a single owner helps keep those attempts from competing.

- [Making Every Harness Durable](https://berreta.franleplant.com/017/making-every-harness-durable/) · [Markdown](https://berreta.franleplant.com/017/making-every-harness-durable/index.md)
- [Pi Durable ♥ Actors: One Agent, One Owner, Any Worker](https://berreta.franleplant.com/023/pi-durable-actors-one-agent-one-owner-any-worker/) · [Markdown](https://berreta.franleplant.com/023/pi-durable-actors-one-agent-one-owner-any-worker/index.md)
