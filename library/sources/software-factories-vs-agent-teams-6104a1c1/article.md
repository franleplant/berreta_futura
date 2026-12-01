# Software factories vs. agent teams
By Zach Lloyd

After two years of rapid change in software development, we are again at a crossroads, with two competing visions for what the future might hold.

Vision one is software factories (e.g. Warp Factories), code-defined, closed-loop systems for continuously measuring and improving cloud coding agents. Software factories are developer infrastructure. Platform teams do “factory engineering” on them to optimize development across an entire product, getting the most productivity from agents while minimizing cost and improving quality. It’s a system design mindset for deploying agents.

Vision two is agent teams (e.g. Devin Bots). In this approach, individuals manage agents to orchestrate complex tasks. For example, you might have a “chief of staff” agent and ask that agent to do a coding project. It decomposes the project into subtasks that different agents take on (e.g. a designer, an implementer), reports on progress, and eventually ships. These teams can also have “always on” agents that proactively fix things, respond to events, and so on. Unlike with software factories, the user experience is more about “managing” agents, akin to how you might manage a person or a team.

Which one is better depends on how you conceive of the problem.

I view the problem as: **how do you securely deploy coding agents to maximize product throughput and quality, while minimizing cost?** I believe this is what businesses care about – there is this magical new technology for building software at scale and they want to make sure they are using it to get the biggest possible competitive advantage.

Put simply: this is an optimization problem. We have a new engineering primitive, the coding agent, and we want to use that primitive as well as we can.

Framing it in terms of optimization immediately leads to a need for measurement; after all, you can only optimize what you can measure. In order to get to measurement, you need reliable, standardized data. In order to get data, you need some amount of centralization and standardization, otherwise that data would be too noisy and heterogenous to do anything with. In order to centralize, you need to move to the cloud and define what a factory is in code. Your factory needs to be open and flexible so you have degrees of freedom for testing different models, harnesses and skills. You need ways of experimenting to see if different configurations perform better. And then you need to be able to feed those learnings back into the system, so it improves over time.

When you frame the problem clearly, the shape of the solution becomes much more obvious. Compared to agent teams, the factory engineering approach is much better suited to solving the optimization problem because it puts measurement, repeatability, and standardization at the center. It allows for a principled approach to improvement in the long run that is missing with agent teams. You want your factory to scale like an engineered system, not like an increasingly large organization (don’t make your agents work in a big company!).

The engineering approach is possible precisely because agents are not people; for the first time in the history of software development we can directly measure, grade and improve how code and products are shipped. We shouldn’t waste this opportunity by anthropomorphizing the technology and treating it like a teammate.

Also, wouldn’t you rather engineer an agent system than manage a team of agents? I’ve been both a builder and a manager for most of my career. You can guess which I prefer.

If you’re interested in learning more about factory engineering, check out the open infrastructure approach of [Warp Factories](https://warp.dev/factories), and [our new course](https://warp.dev/learn) on learning how to build a software factory from scratch.
