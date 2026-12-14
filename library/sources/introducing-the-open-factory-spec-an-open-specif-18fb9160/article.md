# Introducing the Open Factory Spec: An open specification for software factories

By Warp

Today, we're publishing the [Open Factory Spec](https://www.warp.dev/open-source/open-factory-spec) (OFS), an open specification for defining software factories as code, under the [MIT License](https://opensource.org/license/mit).

The systems that build software should be engineered with the same rigor as the software they produce. We're sharing the specification behind Warp Factories to give others a foundation for building their own software factories, tools, and infrastructure.

## What is a software factory?

There's been a lot of discussion recently about what constitutes a software factory, how one should be architected, and what it takes to operate one effectively.

As the industry increasingly moves toward agentic software development, we think there's value in grounding this discussion in something concrete: a technical specification that describes the components of a software factory and how they fit together.

By publishing the [Open Factory Spec](https://www.warp.dev/open-source/open-factory-spec), we're putting forward our perspective on what a software factory is and how it should be architected, informed by our experience building and operating a factory platform for ourselves and our customers.

Our hope is that this specification provides a common reference point for the industry to discuss, implement, and build upon.

We also hope it provides the basis for sharing factory architectures and components across teams, and as part of this, we are publishing specs for common factory shapes we and our customers find useful.

## Software factories should be defined in code

As engineering organizations move from individual coding agents to software factories, they're building increasingly sophisticated systems of agents, workflows, automations, and feedback loops.

These systems encode an organization's engineering knowledge: how work is distributed, how software is written and reviewed, what quality standards are enforced, and how performance is measured.

The factory itself becomes a critical piece of engineering architecture. How it's defined, maintained, and improved will increasingly determine an organization's ability to produce high-quality software at scale.

Just as infrastructure as code changed how we provision and manage infrastructure, factories as code will change how we define, operate, and improve the systems that build software.

## Engineering the system that engineers your software

Defining a software factory declaratively and in code enables teams to apply established software engineering practices to the factory itself.

- **Version it:** Track how the factory evolves, review changes through pull requests, and roll back when necessary.
- **Reproduce it:** Establish consistent configurations that can be shared across teams, projects, and environments.
- **Extend it:** Compose factories from reusable agents, workflows, skills, and evaluation criteria.
- **Improve it:** Experiment with different configurations, measure their impact, and systematically improve performance over time.

Versioning is particularly important. Software factories are constantly evolving as teams adopt new models, refine agent instructions, introduce workflows, and adjust quality standards.

When a factory's performance improves or regresses, teams need to understand what changed. By versioning the factory and measuring its performance, engineering organizations can systematically evaluate which architectural decisions lead to better software, greater throughput, and lower costs.

A version-controlled factory provides the foundation for continuous improvement.

## Introducing the Open Factory Spec

![](media/001.jpg)

The Open Factory Spec (OFS) is a declarative specification for defining the architecture and behavior of a software factory.

It defines a directory structure with a factory.yaml file as its entry point and a set of supporting files that, together, describe how a software factory operates. This includes:

- **Agents:** Their responsibilities, instructions, skills, and model configurations.
- **Workflows:** How work moves between agents, humans, and systems.
- **Automations:** How work is initiated through events, schedules, and integrations.
- **Governance:** The permissions, execution environments, and approval gates that control how agents operate.
- **Evaluation:** How factory performance is measured, benchmarked, and improved.

Together, these files form a version-controlled definition of a software factory that can be maintained and evolved in a repository, just like any other software project.

We've developed this specification through our experience building Warp Factories and operating software factories internally and for customers at scale, merging tens of thousands of PRs through them.

Rather than keeping the specification specific to Warp, we're publishing it under the MIT License so others can adopt it, extend it, and build their own implementations.

## A foundation for an open ecosystem

The software factory ecosystem will benefit from shared architectural conventions.

A fundamental principle of the specification is the separation of a [software factory's definition](https://www.warp.dev/factories/configuration) from the infrastructure that runs it. The specification defines how a factory is configured and how it should operate, while leaving room for different implementations.

To implement the specification, developers can build a runtime that interprets factory.yaml and its supporting files, orchestrates agents and workflows, provisions execution environments, enforces permissions and quality gates, and measures factory performance.

Warp Factories is one implementation of this specification, and we hope others will build their own.

![](media/002.png)

Engineering organizations should be able to invest in building and improving their software factories without locking themselves into any one infrastructure provider. The engineering knowledge, workflows, and quality standards encoded in a factory should be able to evolve independently of the infrastructure that runs it.

A common specification creates opportunities for engineering teams to share reusable factory configurations, developers to build complementary tools, and infrastructure providers to develop their own implementations.

By publishing the Open Factory Spec under the MIT License, we're giving developers and organizations the freedom to adopt it, extend it, and build on top of it, including for commercial use.

Our goal is to accelerate innovation across the software factory ecosystem by giving others a common foundation to build on, rather than having every organization solve the same foundational problems independently.

## Looking ahead

We're still in the early days of software factory engineering. As an industry, we're learning how to architect systems of agents, measure their effectiveness, and continuously improve the way software gets built.

Our vision is for the Open Factory Spec to eventually become a shared industry standard for defining software factories. While Warp will initially maintain the specification, we intend to open its development to broader community participation over time.

For now, we encourage developers and organizations to explore the specification, adopt it, and build on it.

We're excited to see what others build.

[Explore the specification](https://www.warp.dev/open-source/open-factory-spec)
