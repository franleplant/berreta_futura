# What kind of piece is this page?

The text below the line is one captured web page, queued for a printed
magazine that teaches software engineers to stay at the front of building
software with AI. The magazine treats each page by what a reader can take
from it. Name the one kind the page is, by what most of its words are spent on:

- `technique`: the page hands the reader something concrete to apply to how
  they build, run, test, review, secure, or pay for software made with AI: a
  practice, a method, a workflow, an architecture, rules to add or delete, a
  configuration, a policy, or a standard or tool together with how to adopt
  it. The model is a technical article from Anthropic's engineering blog: what
  the team did, how, and what happened, so a reader could do the same in their
  own agents, harnesses, or Claude Code setup. Research counts when a reader
  could change a prompt, harness, or process from it without further research.
  Strip the product names from a vendor post: if a portable procedure
  survives, it is a technique. A technique needs at least one of: concrete
  steps, named rules to add or delete, or a worked example with its results.
  Principles, definitions, and framings without those are a think piece; a
  specification or standard announced without showing how to adopt it is news.
- `model_launch`: the lab that built a new AI model announcing its release as
  something builders can call, run, or fine-tune, including an open-weights
  base checkpoint, with what it can do, its benchmarks, price, or access. A research artifact released with weights that nobody
  would prompt for their work, or a third party's note about someone else's
  release, is not a launch.
- `think_piece`: an argument, explanation, or reflection: an essay, a
  framework for thinking, a definition of a category, a profile or interview,
  a popular account of a field, a forecast. It changes how the reader thinks
  rather than handing them steps. "You should think of X as Y" is a think
  piece. A page whose how-to does not concern software built with AI is a
  think piece too.
- `news`: a report that something happened, with nothing specific for the
  reader to apply: company or lab news, a research result that only reports a
  finding, a survey, a policy or risk update, a short note that something was
  released or built.

Classify by the bulk of the text, not by a news hook inside it. When a page
could be two kinds, choose by what a reader can do after reading it: apply
something (technique), use a new model (model_launch), think differently
(think_piece), or only know that it happened (news).

How this magazine's editor sorted earlier pages:

- technique: "Unhobbling agent harnesses" (harness rules to delete), "Workload
  Authorization Grant: an open standard for secure agent access" (how to give
  agents credentials), "The political economy of multi-agent governance"
  (failures mapped to tested fixes), "How Anthropic's engineers turn ideas into
  AI agents"
- think_piece: "Building Persistent Agents" (defines a category), "The last
  human release of SQLite" (a profile), "FPGA Based HFT Simulator, Part 3" (no
  AI in its how-to), "The Two Frontiers of Intelligence"
- think_piece also: "Clarifying software factories" (principles), "The
  unreasonable effectiveness of ticketing systems" (a framing)
- news: "Introducing the Open Factory Spec" (a spec announced), "A web app for running live transcription through Cohere Transcribe 2"
  (a short note on a demo), "SWE-PreTrain: Solving SWE-bench Tasks with a
  22.8M Model" (a research finding), "Your thoughts on AI" (a survey)
- model_launch: "Introducing GPT-6.3 Astra", "Muse Ember 1.1"

Answer with one JSON object and nothing else, no code fence:

{"kind": "one of the names above", "evidence": "the one sentence from the page that best shows the kind, copied character for character"}

---
