# Formal Methods Education at Brown CS
Posted on 25 November 2026 · The Brown PLT Blog · November 25, 2026

Formal methods (FM) is all the rage now. At Brown CS, however, we’ve been diving deep into FM education for a very long time, embedding it all across our curriculum in progressively more sophisticated ways. If you’re a *student*, here are some of the courses you should take. If you’re a *company* looking to recruit knowledgeable students, here are the courses to look for on transcripts! If you’re an *advisor* looking to recruit graduate students…well, you probably already know about us!

### First-Year Courses

Several of our introductory courses ramp students up to FM-adjacent topics, getting them used to core ideas of software correctness and taking responsibility for the code artifacts. These include CSCI 0111 and 0111E, 0190, and 0200. They cover a variety of topics like

- [property-based testing](https://blog.brownplt.org/2021/01/10/property-based-testing.html) (PBT)
- model-based testing
- [mutation testing](https://blog.brownplt.org/2024/01/01/examplar.html)
- model-view-controller (MVC) enabling [significant testing](https://cs.brown.edu/people/sk/Publications/Papers/Published/plpk-reactor-design/) of model transformations

More recently, we have begun to introduce constraint-solvers (Z3) and even a bit of Lean. We’ve also been deeply [investigating how AI interacts](https://cacm.acm.org/opinion/teaching-novice-computing-and-programming-in-the-agentic-ai-era/) with these ideas, and starting to do [research](https://cs.brown.edu/people/sk/Publications/Papers/Published/fkl-account-agentic-genai-coding/) on adapting our offerings.

### Second-Year Courses

Our intermediate-level courses tackle FM from two different perspectives. The software engineering course, CSCI 0320, reinforces the above content. There is a significant emphasis on PBT, model-based testing, and MVC. 
The discrete mathematics course, CSCI 0220, introduces students to proof through the lens of Lean. The idea of “proofs as discrete objects” comes up periodically throughout the course.

### Upper-Level Courses

Our upper-level courses are taken by both undergraduates and graduate students. Whereas graduate courses (CSCI 2xxx) tend to read papers and have more relaxed assessments, the CSCI 1xxx courses have substantial assignments and projects, often backed by exams. Several of our courses are either directly about FM or relate to FM in interesting and important ways.

We have two headline FM courses:

> **CSCI 1710, Logic for Systems**, focuses on automated, model-theoretic methods. While the specific topics and tools vary year to year, they include model-finding with SAT/SMT solvers, model-checkers, verification-aware languages, and more.

> **CSCI 1715, Formal Proof and Verification**, focuses on proof-theoretic methods. Again, while the specific topics and tools vary by year, a key focus is on proving things with Lean, often in the context of semantics.

These courses are rigorous, but are designed to be accessible to a typical Brown computer science undergraduate. Our goal has long been to significantly grow the FM tent without sacrificing the principles at the heart of the subject.

We also have several core FM-adjacent courses. These include subjects like:

- CSCI 1260, on compilers (with very little on parsing!)
- CSCI 1730, on programming languages, with a focus on [semantics](https://blog.brownplt.org/tags/semantics/) and types, and recently re-tooled for [agentic code generation](https://docs.google.com/document/d/e/2PACX-1vQpgkUp1FOpgECqlyhysTBqcdvLPAtdI5SI4yCHJ82agRnsE6b5vMgsCTxgclnDqbs5PYMV7UOVkNoT/pub)
- CSCI 1951Q, on static analysis, symbolic execution, and related topics

We have even more FM-adjacent courses, such as:

- CSCI 1600, Real-Time and Embedded Software, which is taught from a software engineering and FM perspective
- CSCI 2951O, Foundations of Prescriptive Analytics, a.k.a. combinatorial optimization, which offers rich declarative languages as well as foundations for tools like Z3

Perhaps most unusually, we also offer CSCI 1377, Tools for Thought, which sits at the intersection of FM, design, and psychology, and provides a human-centric perspective on all these materials. This is both a good representation of how we combine FM with cognitive and human factors in our research and teaching, and a great example of the kind of educational innovation we conduct.

### Materials

We don’t just teach our students. We study what works and doesn’t, and distill it into software, books, and sometimes [papers](https://blog.brownplt.org/). Here are some examples:

- our research on [teaching PBT](https://blog.brownplt.org/2021/01/10/property-based-testing.html)
- our philosophy of [gradual formal methods](https://cs.brown.edu/people/sk/Publications/Papers/Published/kn-logic-for-systems/)
- [Forge](https://blog.brownplt.org/2024/04/21/forge.html), our model-finder
- our [LTL Tutor](https://blog.brownplt.org/2024/08/08/ltltutor.html), based on research into [LTL](https://blog.brownplt.org/2022/11/05/little-tricky-logics.html) [misconceptions](https://blog.brownplt.org/2024/07/07/little-tricky-logics-2.html)
- our research on [semantic misconceptions](https://blog.brownplt.org/2024/04/12/behavior-misconceptions.html)
- our [improved version](https://rust-book.cs.brown.edu/) of the Rust book
- our book [*Logic for Systems*](https://forge-fm.github.io/book/)
- our book [*Programming Languages: Application and Interpretation*](https://plai.org/)

But we aren’t just courses and books—we’re also people! We’re a mix of faculty and students who leverage our FM training in lots of different areas. Check us out at the [Cognitive Engineering Lab](https://cel.cs.brown.edu/) (CEL), the [Computing Education group](https://csed.cs.brown.edu/) (CSEd), and [Brown PLT](https://cs.brown.edu/research/plt/).
