# OpenAI and Cisco introduce Shirudo

Berreta Futura · 2026-11-30 · BRIEF · OpenAI

[Article](https://berreta.franleplant.com/024/openai-and-cisco-introduce-shirudo/) · [Issue 24](https://berreta.franleplant.com/024/index.md)

OpenAI and Cisco are launching Shirudo, an open-source runtime that helps teams protect running Linux systems while they roll out patches. In a controlled test, a Codex-generated shield blocked a Java4Shell exploit attempt against a running Elasticsearch service without requiring a restart.

An exploit and a legitimate request may rely on the same Linux operation, and blocking that operation entirely could take the service offline. Shirudo uses eBPF to apply a temporary safeguard, called a shield, which teams can test to see whether it blocks the vulnerable behavior while letting legitimate requests through. Once an operator approves it, the shield is deployed while the service keeps running. Shields are cryptographically signed and verified before loading, and a Trusted Platform Module supports a verifiable record of each protection loaded or removed. Finding a bug today doesn't mean you can patch every system tomorrow.

Our goal is to make tested shields available alongside vulnerability disclosures, so operators can deploy temporary protections while preparing permanent patches. Shirudo is licensed under BSD 2-Clause, and we're inviting developers, security researchers, and infrastructure operators to help build it.

## Original sources

- [OpenAI and Cisco introduce Shirudo](https://openai.com/index/introducing-shirudo/) · 2026-11-23
