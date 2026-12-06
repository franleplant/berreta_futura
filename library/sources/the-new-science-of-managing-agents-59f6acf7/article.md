# The New Science of Managing Agents

By Barrett Lattimer, Derek Chong, Ananjan Nandi, Xu Li, Dilara Soylu, Simon Yu, Jiuding Sun, Christopher D. Manning, Arvind Karunakaran, Weiyan Shi · Agent Sciences Research Initiative · December 1, 2026

Principles for organizing and scaling AI agent systems

As AI agents take on more complex tasks, how they are managed increasingly determines how well they perform. The same set of agents often succeed or fail at the same task depending solely on how they are managed. Yet effective agent management remains more art than science, relying on expert intuition and trial and error. We propose **Agent Management Science** (AMS): the study of how to organize and oversee one or more AI agents to achieve specific goals.

We turn to decades of research on human management as a starting point for discovering AMS. Drawing on this literature, we design a mathematical prover system that more than doubles GPT-6.1 Sol's success rate on the hardest ArXivMath problems. We also show that established management science concepts such as *groupthink*, *contingency theory*, and *superstitious learning* also apply to AI agents. Our findings reveal an initial set of principles for agent management and point towards a broader research agenda for AMS inspired by human management science.

## We need a science of agent management

Prior work has shown that effective management can improve agent performance, yet there is still little consensus on how agent systems should be organized or scaled. Even when all agents use the same underlying model, the effect of changes to an agent system is difficult to predict. [Adding agents](https://arxiv.org/html/2602.03794v1) or making simple [organizational changes](https://arxiv.org/html/2512.08296v3) can lead to substantial performance gains, significant degradation, negligible differences, or even the emergence of [harmful collective behavior](https://www.redwoodresearch.org/research/hugging-face-incident).

We propose **Agent Management Science** (AMS): the study of how agents and agent systems are directed, organized, overseen, and developed in order to achieve specific goals. AI researchers and practitioners currently navigate this space using intuition, heuristics, folk wisdom, and manual trial and error. But as [forty percent](https://www.mckinsey.com/capabilities/quantumblack/our-insights/the-state-of-ai) of large US companies scale their AI agent deployments this year, we desperately need principles and models for managing agents that can generalize broadly across tasks and domains.

**Figure 1.** Agent management spans technical and domain-specific layers and dimensions.

## Lessons from human management

**Management science** (MS) in the human space has spent decades studying how people organize, coordinate, communicate, and learn to get work done, even at massive scales. Several of its core concepts and assumptions are particularly relevant to agent systems:

- **[Bounded rationality](https://plato.stanford.edu/entries/bounded-rationality/):** Workers have limited information and reasoning capacity, and must allocate resources to searching for good solutions.
- **[Organizational information processing](https://link.springer.com/article/10.1186/s41469-018-0029-2):** Processing and communicating information within organizations is necessary but comes at a cost.
- **[Organizational learning](https://www.adb.org/publications/primer-organizational-learning):** Workers can learn from their own discoveries as well as those of workers around them, but they can also learn spurious correlations.

We do not expect every finding from MS to transfer to AI agents. Humans and agents differ fundamentally: agents do not have the same incentives and motivations as humans, and mechanically they can be rolled back, replayed, and forked to try alternatives. But MS still offers a rich source of hypotheses about how agent systems might behave and how we may optimally design them. We show next how some of these insights transfer directly to AMS and help us build a radically more capable agent organization.

## Building better agent systems with management science

We test whether management science can help us design more capable agent systems in a particularly challenging domain: solving research-level mathematical problems. Existing approaches often use multiple agents to iteratively generate, verify, and refine proofs. However, they face a fundamental trade-off: collaborating agents tend to converge prematurely on the same ideas (getting trapped in **idea basins**), while independent agents cannot reason collaboratively to build on one another's discoveries.

**Figure 2. Our management science-inspired prover.** Our system goes through 3 phases, the design of each of which is directly inspired by existing management science literature.

Fortunately, management scientists have studied closely related problems for decades. A key insight from MS is that exploration and exploitation benefit from different organizational structures. We therefore create a system that reorganizes its agents across different phases of problem-solving, based on MS-inspired intuitions about optimal structures for those phases:

- **Decoupled exploration.** Parallel agents independently discover promising candidate answers.
- **Coupled proving.** Each answer is assigned to an isolated team of four collaborating agents, which are tasked with proving or disproving the answer.
- **Independent decision rights.** A separate agent judge independently verifies each proof.
- **Backtracking.** When a proof is rejected, the system revisits earlier search states and explores alternative candidates proposed by the exploring agents.

**Figure 3. How our prover explores idea basins.** From the problem (the pin), a naive system settles into one idea basin and stays there. Our prover explores, proves and judges. After each rejected proof it goes back to a state it kept, until a proof holds: the answer (the flag).

Ideas behind each step

| Step | Idea used | How this is implemented |
|---|---|---|
| Explore | From management science: **Have every agent challenge its own beliefs** (Devil's advocacy and dialectical inquiry) | Each explorer runs for five turns with Python, then proposes alternative beliefs and approaches. |
| Prove | From management science: **Small teams make it easier to agree on an answer** (Consensus) | Each new candidate answer gets an isolated team of four agents, which assumes it is correct and works toward a proof. |
| Judge | From management science: **Keep the judge separate from what it judges** (Separating generation from evaluation) | An independent verifier, separate from the proof team, accepts or rejects each submitted proof. |
| Go back | From AI research: **Search should be able to backtrack after failure** (MAP-Elites) | Every state goes into an archive. Each round samples one uniformly, picks a counterfactual variation, and rolls it out. |

**Figure 4. The four steps of the prover, and the ideas behind them.** We map each phase of the prover swarm to the ideas that inspired it, and provide an explanation of how they are implemented.

**Results.** We evaluate this prover on the 23 most difficult mathematical research problems from the September and October 2026 splits of ArXivMath, using GPT-6.1 Sol at medium reasoning effort. ArXivMath is a benchmark of math problems constructed from ArXiv submissions every month, to ensure that the frontier models have not already been trained on the answers. We find that a swarm of independent agents solves **35%** of the problems, the coupled prover alone solves **57%**, and our full system solves **78%**. Remarkably, by building on established management science insights, it took us **less than a week** to design our system. This highlights the potential of MS as a powerful starting point for discovering AMS.

Implementation details

The search repeats these steps until the verifier accepts a proof or the compute budget runs out:

1. An exploration agent runs for five turns with access to Python before generating alternative beliefs and possible approaches.
2. Earlier states are retained in an archive.
3. A state is sampled uniformly from the archive, a counterfactual variation is selected, and the resulting trajectory is rolled out.
4. New trajectories are added to the archive.
5. Newly discovered candidate answers trigger isolated four-agent proof teams.
6. Proof teams' final findings are made available to explorers, but their internal communications are not.
7. An independent verifier determines whether a submitted proof is accepted.

## Humans and agents have similar management problems

Our prover shows how insights from MS can inform the design of more capable agent organizations. But can MS also guide the discovery of AMS? Through three small experiments, we find that concepts from MS have parallels in how agents should **communicate, organize, and learn**. This allows us to formulate our first AMS principles, and draw on established MS research to identify further directions of inquiry. We probe some of these directions through preliminary experiments, and are able to validate their promise.

Related work: Overview of management science

Organizations are a multi-agent system with identifiable boundaries and system-level goals toward which the constituent agents' efforts are expected to make a contribution. Organizations are generally comprised of four major components, task, structure, members, and technology. Varying levels of hierarchy structures emerge within an organization, which is the clustering of interdependent groups of people in order to make coordination easier.

Organizations learn from history through the formulation of routines. Routines are a repeated pattern of interdependent actions carried out by multiple actors and can dynamically evolve over time. Organizations can both explore and exploit a problem space but learning drifts towards exploitation, which can be mitigated via regulatory functions like turnover within a company and different rates of learning and socialization among individuals. Patience is a virtue, and learning that is somewhat slow and somewhat imprecise is often advantageous.

Organizations often learn from small sample sizes in history which can be done through counterfactual replays of history but also has potential drawbacks. Noisy outcomes can be falsely attributed to an action leading to superstitious learning, and survivorship bias can make risky and spurious strategies look strong. Local optima can trap organizations as the solution space is often jagged. Problemistic search tries to find a solution to a problem by searching locally and selecting solutions greedily, and the hot stove effect can dissuade exploration in promising solution space because of a single bad noisy result oftentimes leading to a locally optimal solution. Organizations can also fall prey to competency traps, being biased towards suboptimal tools they are already familiar with.

It's generally accepted via contingency theory that there is no one-size-fits-all organization. Instead, their structure is highly dependent on the problem space. Optimal organization structures are selected in a market with population ecology and neo-institutional theory states that structures speak through legitimacy and isomorphism rather than efficiency. Indeed, what an organization learns from other organizations can often be an echo of its own previous knowledge.

### Finding 1: Agent teams suffer from groupthink too

Agents that communicate too closely will converge on the same ideas, right or wrong.

**Figure 5. Opinion collapse in communicating agents mirrors human groupthink.** On 25 MathArena problems, the share of agent pairs that gave the same wrong answer rose from 11% when agents worked independently to 33% when they read a peer's work every turn.

**Experimental findings.** As discussed in the previous section, communication allows agents in a team to build on one another's reasoning, but it can also reduce the diversity of ideas explored by them. To further investigate this phenomenon, we ran teams of eight **Qwen3.5-9B** agents on 25 challenging mathematics problems from **MathArena**, varying how frequently agents could read one another's work. More frequent peer reading increased the proportion of agent pairs agreeing on the **correct answer from 28% to 44%**, but also increased the proportion agreeing on an **incorrect answer from 11% to 33%**. Therefore, we find that agents are susceptible to groupthink, which can amplify both the right and wrong biases.

**Insights from MS.** Research on groupthink and organizational learning in MS anticipates these findings, and also offers a rich body of knowledge on how to manage convergence. For instance, intermittent communication can help human groups preserve independent thinking while still reaping the benefits of collaboration. We anticipate that decades of research on **information exchange and collective reasoning** in human organizations can guide the discovery of further AMS principles in the space of agent communication. One particularly promising direction is: **Can we dynamically adapt communication patterns within a team to the demands of the task at hand?**

**Preliminary validation.** To further inform this direction, we test the trade-off created by inter-agent communication across 20 children's story prompts, using three Qwen2.5-7B agents tasked with developing each prompt into fleshed-out story proposals. We find that communication reduces idea diversity by **12.5%** (from 2.80 to 2.45 distinct plots per prompt) while increasing aggregate quality scores by **5%** (from 4.25 to 4.46 out of 7).

Experimental details

- **Model** Qwen3.5-9B
- **Benchmark** The first 25 problems from MathArena's Apex Shortlist, a collection of challenging mathematics problems from recent competitions and olympiads
- **Team** Eight agents
- **Budget** 20 steps per agent, with access to Python
- **Peer reading** When enabled, an agent could see the Python file of a randomly selected peer
- **Conditions** Independent agents; peer reading with 25% probability per turn; peer reading at every turn
- **Measure** Agreement between pairs of agents' final answers

| Communication condition | Both agents correct | Same wrong answer |
|---|---:|---:|
| Independent agents | 28% | 11% |
| 25% peer-reading probability per turn | 32% | 25% |
| Peer reading every turn | 44% | 33% |

These percentages describe pairwise outcomes, not the percentage of problems solved by the entire team. The two columns represent selected outcome categories and do not sum to 100%.

### Finding 2: There is no single best org structure

The structure of an agentic system needs to be tailored to the task at hand.

**Figure 6. No one agentic structure can be optimal on every task.** On 18 ProgramLab tasks, a coupled team (one group of ten agents) scored higher on 14 tasks, while a decoupled team (two groups of five) scored higher on the other four.

**Experimental findings.** Given a fixed number of agents, is there a universally optimal agentic structure? We evaluated two organizational structures for teams of ten **GPT-6 Luna** agents using the Codex harness across 18 **ProgramLab** tasks. In one structure, all ten agents communicated freely in a flat, coupled structure, while in the other, they were put into two decoupled clusters of five each. We find that relative performance between these structures spans nearly **20 percentage points** across tasks, from **+13.1 points** in favor of the coupled team to **−6.5 points** in favor of the decoupled teams, with **no structure emerging as a clear winner**. Therefore, we propose a **no-free-lunch theorem for agentic systems**: the optimal system structure is inherently task-dependent.

**Insights from MS.** Contingency theory in MS already establishes a no-free-lunch theorem for human organizations, and goes further to study how organizational structures should be matched to the demands of the work. For instance, one way to characterize these demands is in terms of the **information that must be exchanged among workers**. One particularly promising AMS direction resulting from this is: **Can we also predict the optimal organizational structure of an agent team by modeling the information-processing demands of the task?**

**Preliminary validation.** To further explore this question, we use a set of 2 microapps as a testbed and compare two agent architectures using Qwen2.5-7B: a flat iterative loop, in which an agent makes three attempts to fix a bug with access to the previous iteration's output, and a structured pipeline with dedicated design, build, and test agents. The flat architecture successfully fixes **100%** of bugs that surface during normal operation of the app, but fails to resolve any edge-case bugs. In contrast, the design–build–test pipeline achieves a consistent **67%** success rate across both categories, suggesting that specialization improves robustness at the cost of performance on more straightforward tasks.

Experimental details

- **Model** GPT-6 Luna
- **Harness** Codex
- **Benchmark** ProgramLab, which evaluates agents on program reconstruction tasks
- **Tasks** 18
- **Team** Ten agents in both configurations
- **Configurations** One group of ten agents; two groups of five agents

In the documented ten-agent coding runs, the group of ten shared one message board. Each group of five had its own board and access to a common board. Agents reconstructed programs from binaries and documentation, and each group's branch was scored on hidden tests. The available records do not link those settings to individual tasks in the 18-task comparison.

The comparison motivates a further hypothesis: tasks requiring substantial information exchange may benefit from larger, closely coordinated groups, while tasks that can be divided into independent subtasks may benefit from more isolated teams. The current experiment does not establish which task characteristics determine the better structure.

### Finding 3: Learning from experience is fundamentally hard

Agentic self-improvement is ineffective without meticulous feedback design.

**Figure 7. Gains seen during meta-optimization are rarely replicable after the run.** Of 150 optimizer edits that initially beat their parent on τ²-Bench, only 22% still scored at least one standard error higher on re-evaluation.

**Experimental findings.** As agents increasingly optimize their own harnesses, how reliably can they extract learning signals from the noisy, aggregated evaluation feedback they typically receive during the search process? We analyzed **150** candidate edits that outperformed their parents during 43 meta-optimization runs using GEPA, MetaHarness, and AdaEvolve on τ²-Bench. Upon re-evaluation, only **22%** of these edits retained an advantage of at least one standard error over their parents, while **71%** fell within one standard error and **7%** performed worse by more than one standard error. These findings show that **winner's curse** can impair agentic optimization: by mistaking favorable evaluation noise for progress, optimizers may retain ineffective changes and artificially raise the bar for subsequent candidates.

**Insights from MS.** MS has long studied how organizations can draw the wrong lessons from their experiences, a phenomenon known as superstitious learning. The field has also investigated how organizations can learn more reliably through mechanisms such as **structured experimentation and consideration of alternative histories**. One particularly promising AMS direction here is: **How can agentic optimizers extract reliable learning signals beyond the noisy evaluations encountered during search?**

**Preliminary validation.** One promising approach suggested by MS is to use **counterfactuals** to extract more fine-grained learning signals from feedback. We explore this in a toy setting where a shared checkout codebase serves 20 grocery stores. A simple meta-optimizer powered by Qwen2.5-7B uses receipts labeled by store owners to propose code edits that improve checkout accuracy. Introducing counterfactuals reduces the fraction of undetected wrong proposals (incorrect edits that still agree with all five observed receipts) from **52.5%** (21/40) to **27.5%** (11/40) over a dataset of 40 edits.

Experimental details

- **Benchmark** τ²-Bench
- **Optimizers** GEPA, MetaHarness, and AdaEvolve
- **Sample** 150 candidate edits that initially outperformed their respective parents during optimization
- **Re-evaluation** Candidates were compared against their respective parents again
- **Criterion** An advantage of at least one standard error over the parent

| Re-evaluation outcome | Percentage of candidate edits |
|---|---:|
| Better | 22% |
| Noisy | 71% |
| Worse | 7% |

Only 33 of the 150 initially promising candidates retained an advantage of at least one standard error.

## Autoresearch is unlikely to solve agent management

If management science can help us discover better ways of organizing agents, could we also automate the process of discovery of AMS? As agents become increasingly capable of modifying and evaluating their own architectures, autoresearch seems like a natural approach to exploring the space of AMS. But discovering an agent organization that works well is different from discovering generalizable principles about *why* it works. We present several reasons why discovering these principles through automated search alone is difficult:

- **A vast design space.** Tools, memory, prompts, organizational structures, and communication protocols interact in ways that are difficult to study in isolation.
- **Limited evidence.** Few effective agent organizations are well documented, and many real-world domains lack reliable evaluations.
- **Expensive, noisy experiments.** Running an organization of agents for hours may yield only a noisy indication of whether a particular configuration works.
- **Domain dependence.** An effective way of organizing agents for mathematical discovery may be poorly suited to software engineering or legal research.

![Two paths start from the same agent system. The orange autoresearch path tries one system after another and ends unsure, its robot marked with a question mark. The blue autoresearch + AMS path makes a few chosen changes, ending with guardrails, to reach the starred system; its robot smiles.](media/001.png)

**Figure 8. Searching for an agent system, with and without AMS.** In this illustration, a lawyer uses domain knowledge and agent management principles to guide the search for an agent system for legal work.

In a design space like this, good scientific priors are particularly valuable. Management science could serve as one source of these priors, but domain practitioners also have deep knowledge of how complex work should be divided, coordinated, and evaluated in their domains. These sources of knowledge can help us decide which interventions to investigate and which findings might generalize. Autoresearch can then help us test, refine, and build on these insights.

## Open questions

Companies like Amazon use management science and operations research to execute extraordinarily complex work efficiently and at massive scale. Our preliminary findings suggest that similar gains may be possible with agent systems: even without changing the model, changes to how a team explores, communicates, and is structured can produce large differences in what it can achieve. Below, we outline some open research questions that could help unlock these gains:

| Topic | Open question |
|---|---|
| Scaling | **Q1** When does adding another agent help?<br>We have scaling laws for data and compute, but none for agents. How do performance and cost change with the number of agents, and how much can better organization substitute for more of them? |
| Scaling | **Q2** Which findings hold across models, tasks, and team sizes?<br>Do principles found with small models and small teams still hold for stronger models and larger ones? |
| Interaction | **Q3** What is the best communication medium for agent teams?<br>Human organizations use different tools for different tasks, such as Slack or GitHub. How can we use the differences between humans and agents to inform a new type of communication medium for agents? |
| Interaction | **Q4** How do agent teams behave when they interact or compete?<br>Interaction between separate teams is understudied. How is it different from two agents interacting? Competition in particular could create interesting incentives that change how teams operate optimally and perform. |
| Organization | **Q5** Which properties of a task predict the best structure?<br>Contingency theory states the best structure depends on the task. Can we predict that structure from measurable properties of the work, rather than search for it each time? |
| Organization | **Q6** What structure emerges from a team when none is imposed?<br>Left alone, human groups develop roles, leaders, and norms. Do agent teams follow the same pattern, and does the structure they settle into work as well as one we design? |
| Humans and agents | **Q7** What shapes a team when self-interest does not?<br>Much of organization design is about managing incentives, but AI agents may not have the same self-interest. Are new structures possible when those incentives are absent? What if agents are given incentives fundamentally different from those of humans? |
| Humans and agents | **Q8** What can agent organizations teach us about human ones?<br>Agent organizations can be replayed, resampled, and rerun under counterfactual conditions, which human organizations cannot. Which lessons from agent teams can carry back to human organizations? |

With frameworks like [Shepherd](https://github.com/shepherd-agents/shepherd), many of these questions can already be investigated using small models, modest compute budgets, and carefully designed experiments. At [ASRI](https://agent-sciences.org/), we are working to uncover the principles of agent management and turn them into practical ways to build and scale agent systems.

## Example systems

The following five agentic processes put various Agent Management Science principles into practice. Open them in our agent system builder to see how the agents divide the work. The builder also allows you to modify and share these workflows. Its code is [open source](https://github.com/agent-sciences/builder), if you want to tinker with it.

- **[Prepare meeting minutes](https://agent-sciences.org/builder/?system=prepare-meeting-minutes)**: Agents extract decisions, action items, and open questions separately. A reviewer checks the minutes against the transcript.
- **[Review a draft](https://agent-sciences.org/builder/?system=review-a-draft)**: Three reviewers read your draft independently. A fourth agent combines their feedback and highlights where they disagree.
- **[Write a story](https://agent-sciences.org/builder/?system=write-a-story)**: One agent invents five premises and another picks one. The writer sees only your topic and the winning sketch.
- **[Create an image](https://agent-sciences.org/builder/?system=create-an-image)**: Three agents pitch visual directions for your concept. A reviewer checks the chosen brief before the image is generated.
- **[The prover](https://agent-sciences.org/builder/?system=prover)**: A proof team builds on independent attempts at a math problem. An outside judge accepts the proof or sends it back.

## Code and logs

Our code, logs, and example systems are on GitHub:

- **[Experiments](https://github.com/agent-sciences/agent-management-science-results)**
- **[Builder](https://github.com/agent-sciences/builder)**
- **[Systems](https://github.com/agent-sciences/systems)**

## Acknowledgements

We thank [Gavin Lee](https://modelanswer.com.au/gavin-lee/), Ivan Lim, Aman Kumar, [Pranjal Aggarwal](https://pranjal2041.github.io/), and [Harshit Joshi](https://harshitjoshi.com/) for feedback on drafts of this post.
