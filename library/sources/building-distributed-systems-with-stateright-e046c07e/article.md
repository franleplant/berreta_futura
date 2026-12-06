# Building Distributed Systems With Stateright
By Murat Demirbas · Metadata · April 01, 2021

Stateright is a model checker for distributed systems. It is provided as a Rust library, and it allows you to verify systems implemented in Rust. [It is openly available on GitHub](https://github.com/stateright/stateright) and the developer, Jon Nadal, is looking for contributors and new users.

On Tuesday Jon gave a presentation to us on Zoom. He made [his presentation slides available here.](https://www.stateright.rs/2021-03-30) We have also recorded Jon's presentation and the Q&A and demo sessions in entirety.

The highlights of Stateright are:

- great visualization support,
- time travel debugger: which helps you go back/forth and choose to explore another branch from a given point of the current execution (in the Figure below, the Next Steps heading provide possible next steps to choose from),
- an actor-based model,
- an [embedded linearizability tester,](https://github.com/stateright/stateright/blob/a7f9a73806f2d6209126c3864b34b3be484a74ef/src/semantics/linearizability.rs#L180-L247)
- and extensive [docs](https://docs.rs/stateright/0.24.1/stateright/) and [Rust book for introducing the concepts.](https://www.stateright.rs/)

![](media/001.png)

The model trait has state, init_states, actions, next_state, and properties.

![](media/002.png)

Similarly there is an actor trait you can implement, and model check as follows.

![](media/003.png)

The Rust book for Stateright gives examples of [model checking ABD protocol in Rust](https://www.stateright.rs/achieving-linearizability.html) and the chapter on Paxos protocol is coming soon.

To improve the performance of model checking, the checker fingerprints states and digests states into 64 bit integers. Rust is also a fast language because it does not do much pointer hopping. Jon said he will try to implement dynamic partial order reduction to improve the performance of model checking further. The model checker is already parallel, but running on many machines in a distributed fashion can also be added.
