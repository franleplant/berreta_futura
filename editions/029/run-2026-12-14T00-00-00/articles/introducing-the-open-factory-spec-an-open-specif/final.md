---
source_ids:
- introducing-the-open-factory-spec-an-open-specif-18fb9160
content_mode: article
label: ARTICLE
---

Today, we're publishing the Open Factory Spec (OFS), the specification behind Warp Factories, under the MIT License. It defines software factories as code: a factory.yaml file and its supporting files describe agents, workflows, automations, governance, and evaluation. A factory defined this way can be versioned, reproduced, extended, and improved like any other software. The definition stays separate from the infrastructure that runs it. Warp Factories is one implementation, and we hope others will build their own.

## Why a specification

As the industry moves toward agentic software development, we think there's value in grounding the discussion of software factories in something concrete. OFS is our perspective, informed by building and operating a factory platform for ourselves and our customers. We hope it becomes a common reference point and a basis for sharing factory architectures, so we're also publishing specs for common factory shapes.

## Why code

The systems that build software should be engineered with the same rigor as the software they produce.

Factories encode an organization's engineering knowledge: how work is distributed, written, and reviewed, which quality standards are enforced, and how performance is measured. How a factory is defined, maintained, and improved will increasingly determine an organization's ability to produce high-quality software at scale. Infrastructure as code changed how we provision and manage infrastructure. Factories as code will change how we define, operate, and improve the systems that build software.

Versioning is particularly important. Factories change constantly as teams adopt new models, refine instructions, introduce workflows, and adjust standards. When performance improves or regresses, teams need to understand what changed.

## What it defines

A directory with factory.yaml as its entry point, plus supporting files for:

- **Agents:** responsibilities, instructions, skills, and model configurations.
- **Workflows:** how work moves between agents, humans, and systems.
- **Automations:** how events, schedules, and integrations initiate work.
- **Governance:** permissions, execution environments, and approval gates.
- **Evaluation:** how performance is measured, benchmarked, and improved.

We developed it operating factories internally and for customers at scale, merging tens of thousands of PRs through them.

## Definition apart from infrastructure

An implementation is a runtime that interprets factory.yaml, orchestrates agents and workflows, provisions execution environments, enforces permissions and quality gates, and measures performance. Organizations should be able to invest in their factories without locking themselves into one infrastructure provider. The MIT License permits adoption, extension, and commercial use.

## Looking ahead

We're still in the early days of software factory engineering. Our vision is for OFS to eventually become a shared industry standard. Warp will initially maintain it, and we intend to open its development to broader community participation over time.
