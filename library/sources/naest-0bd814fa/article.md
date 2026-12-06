# NAEST

localhost research · November 30, 2026

Introducing NAEST, a nested variant of FAEST that brings watch-only wallets and stealth addresses to post-quantum Bitcoin.

At Localhost, [we’ve](https://lclhost.org/blog/post-quantum-cryptography-group/) [been](https://lclhost.org/blog/prawns/) [digging](https://lclhost.org/blog/quantum-workshop-2026/) into Bitcoin’s post-quantum problem. With no reliable timeline for a cryptographically relevant quantum computer and the quickly advancing prowess of AI-enhanced cryptanalytic research, we, like many in the Bitcoin community, believe Bitcoin must remain grounded in conservative cryptographic assumptions. Moving too quickly toward newer, less-tested primitives risks trading one systemic risk for another.

Conservatism alone, however, does not tell the whole story. Choosing a post-quantum signature scheme means balancing security assumptions and resource consumption with the ways we want to use Bitcoin.

More specifically, we analyze schemes on three axes: conservativeness, performance, and functionality. How conservative a scheme is depends on a variety of factors:

- Does Bitcoin already depend on its underlying assumptions?
- How long has it been around, and how much public cryptanalysis has it withstood?
- How minimal are its security assumptions, and how hard is it to implement and use correctly?
- Has it been vetted through a standardization process such as NIST’s?

Performance is the practical cost a scheme imposes on the network and on individual participants. Signature and public key sizes, verification speeds, key generation and signing times all factor into the equation. Network-wide considerations carry the most weight, as verification speeds and signature sizes have acute effects on block validation and template construction times, as well as the speed at which blocks propagate and the costs of operating a node.

When examining a scheme’s functional flexibility, we hope to see support for efficient thresholdization, distributed key generation, signature aggregation, adaptor signatures and scriptless scripts, hardened and non-hardened hierarchical key derivation, silent payments, batch signature verification, and other advanced constructions that are available to us with ECDSA and Schnorr.

Certainly, the absolute most conservative option is to depend solely on the assumptions of a hash function. In a sense, this actually narrows Bitcoin’s cryptographic trust window, as now not only does mining depend on the one-wayness of a hash function, but the signatures can as well. The excellent [SHRINCS](https://github.com/SHRINCS/shrincs-bip/blob/main/SHRINCS.md) proposal seeks to drive towards this cryptographic narrowing with a set of signature schemes with Bitcoin-focused parameterizations.

At a high level, SHRINCS offers its users two signing pathways: a stateless one based on NIST-standardized SLH-DSA, and a stateful one (FXMSS), an XMSS-derived tree of WOTS+C signatures. These two paths have different performance and functionality profiles.

By post-quantum standards, both SHRINCS paths [verify rather quickly](https://github.com/SHRINCS/shrincs-bip/blob/main/SHRINCS.md#verification), since their parameters keep verification to a modest number of SHA-256 compressions, an operation modern CPUs accelerate in hardware. Because the stateless path requires more compressions, it is the [more expensive](https://conduition.io/code/fast-slh-dsa/) of the two schemes, but still within acceptable bounds.

Unfortunately, the story around [signing](https://conduition.io/code/fast-slh-dsa/) is less compelling, as building many merkle subtrees from scratch is costly, even with optimized hardware. On resource-constrained hardware, a stateless signature can take [dozens of seconds to generate](https://blog.blockstream.com/hardware-wallets-post-quantum-signatures). Thankfully, signing is a local operation that is expensed only to the signer. Additionally, there are some [novel optimizations](https://x.com/riva_labs/status/2092240386865479828) that are being actively explored.

In the context of functionality, SHRINCS’ underlying hash-based signatures schemes are not very flexible. First is the notable problem of state management. While high-volume custodians or exchanges may build the infrastructure to manage signing state in exchange for smaller signatures, most self-custody setups [cannot safely guarantee monotonic state across devices and restores](https://www.ledger.com/blog-shrincs-bitcoin-post-quantum-migration). In practice, SHRINCS “stateless fallback” is likely to become the primary signing path for a large share of Bitcoin users, not an edge case.

Beyond state management, hash functions have no algebraic structure. In fact, hash functions like SHA-256 are deliberately designed so that their outputs have no exploitable relationship to their inputs. Most of the features we listed earlier depend on keys and signatures that can be combined, tweaked or split with simple arithmetic. Hash-based keys offer no arithmetic to work with. Anything beyond plain signing means computing on the hash function itself.

Thresholdization shows the problem clearly. With Schnorr, signers who each hold a share of a key can each compute a share of the signature, and the shares simply add up. With a hash-based key, the shares don’t hash to anything useful. A group sharing a key often has to evaluate SHA-256 together under general-purpose MPC, which is costly in time, bandwidth, and computation.

You can partially work around this problem with creative protocols. [PRAWNS](https://lclhost.org/blog/prawns/), our recent work, does just that–but the protocol’s efficiencies are not free. Key generation needs a trusted dealer. Additionally, the technique doesn’t apply directly to SHRINCS’ stateless path.

The problems that thresholdization protocols face leak into other areas as well. SHRINCS does not support adaptor signatures, so no scriptless scripts. Batch verification offers no algebraic shortcut, and there’s no Diffie-Hellman-style shared secret to build silent payments on. And there is no support for non-hardened key derivation (watch-only wallets).

The question everyone is asking is: can we remain in Bitcoin’s conservative trust window while preserving some of these beloved features?

Perhaps we can, if we consider that window to include battle-tested symmetric primitives. One scheme we’ve been researching offers a promising research direction. It’s called [FAEST](https://faest.info/).

FAEST is interesting for a number of reasons. First, it leverages AES, which in the landscape of symmetric cryptography is uniquely battle-tested. It has been a NIST standard for roughly a quarter century and the best known attack on AES-128 “[does not threaten the practical use in any way](https://link.springer.com/chapter/10.1007/978-3-642-25385-0_19#:~:text=does%20not%20threaten%20the%20practical%20use%20of%20AES%20in%20any%20way).” AES-128 is even [the yardstick](https://csrc.nist.gov/projects/post-quantum-cryptography/post-quantum-cryptography-standardization/evaluation-criteria/security-%28evaluation-criteria%29#:~:text=key%20search%20on%20a%20block%20cipher%20with%20a%20128%2Dbit%20key%20%28e.g.%20AES128%29) for NIST’s Category 1 post-quantum security. Even when a frontier lab [recently aimed](https://assets.claude.com/c88771e1bf5ee8885349eed05e5484c0e5f7e02b.pdf) an internal model at AES, the headline result was merely a minor refinement to a 13-year-old theoretical attack on reduced-round AES-128.

Second, FAEST doesn’t add any structured hardness assumptions. Its security rests entirely on symmetric primitives: AES, plus standard PRGs and hash functions, combined with a proof system whose core is information-theoretically sound. It needs no lattices, codes, or other number-theoretic assumptions.

Third, much like a Schnorr signature, a FAEST signature is a proof. While a Schnorr signature is a zero-knowledge proof that the signer knows the discrete log x of their public key P = xG (made non-interactive with the Fiat-Shamir transform), a FAEST signature is a statement that proves knowledge of an AES key.

This is in contrast to SHRINCS which treats SHA-256 like a black box. Signing reveals selected hash preimages and authentication paths, while verification recomputes hashes and checks that they lead back to the public key–nothing about the signature says anything about what happens inside SHA-256. Because there is no statement that can be adjusted beyond “this signature verifies,” proving anything about the underlying key would require a general-purpose proof system (such as a SNARK).

Because FAEST’s design rests on proving a statement, you have some underlying flexibility. Proving something *else* means extending the circuit the proof already covers, not adding a separate proof system. However, unlike Schnorr’s extensions (e.g. MuSig2), new statements need a verifier that understands them. That means doing the work up front: the verifier adopted in consensus has to support the statements Bitcoin depends on most, like watch-only wallets. This isn’t free, as new statements need a security analysis and have an effect on the scheme’s performance, but it echoes, in a different form, the flexibility that has made Schnorr so productive.

Additionally, because a FAEST signature is a zero-knowledge proof, it reveals nothing about the key. As with Schnorr, FAEST is truly stateless: the same key can sign as many times as needed, with no counter to keep in sync across devices or restore from backup.

Performance of FAEST varies depending on the parameter set. Unlike SHRINCS, we haven’t modified the default parameters for Bitcoin’s use-case. With the off-the-shelf variants of FAEST, we think the 128f (the “fast” parameter) set is most interesting. It has a 32-byte public key and a 5,170-byte signature compared to 5,777 bytes for SHRINCS’ stateless path. We’ve done some benchmarking against SHRINCS SLH-DSA parameter set which you can find [here](https://gist.github.com/lclhostresearch/58cf202588d16280bf22577386ad11a1). In our benchmarks, we found FEAST signature verification to be 1.2 - 3.27x slower depending on the available machine’s instructions.

Producing a FAEST signature, on the other hand, is far faster: on our machine, FAEST-128f signs in 0.3 ms, versus 27–122 ms for SHRINCS’ stateless path depending on implementation. A stateless SHRINCS signature costs roughly 1.7 million SHA-256 calls to produce and about 1,500 to verify. A FAEST signature, by contrast, proves a single AES evaluation, and signing costs only about 1.6x as much as verifying, compared with roughly 1,000x for stateless SHRINCS.

As a note, extending FAEST for advanced functionality (e.g. watch-only wallets), does change these numbers. We explore that in the Delving Bitcoin thread linked at the end of this blog post.

---

We’re not alarmists. We also don’t believe we have unbounded time to debate what post-quantum signature scheme Bitcoin should seriously consider for deployment. If there is a time to discuss alternatives, it’s now. And we believe FAEST offers an interesting view into an alternative approach to conservative post-quantum signature schemes. Black-box style hash-based signatures are a powerful tool, but they are not the only one at our disposal.

We would like to propose FAEST as a potential alternative to SHRINCS’ stateless path, SLH-DSA, with an architectural caveat: SHRINCS’ native hybrid key format would need to be changed.

Adapting FAEST to Bitcoin requires some work. This includes:

- Investigate efficient threshold signing and distributed key generation, including whether participants can jointly produce a signature accepted by the same single signer verifier. Public key derivation, stealth addresses, and other advanced constructions are additional directions. Each requires its own security analysis and performance evaluation to establish what functionality can be supported and at what cost.
- Explore the tradeoffs between signature size, verification time, and signing time under Bitcoin’s requirements. Parameters controlling VOLE generation, commitment openings, and signing-side grinding provide possible tuning directions. The goal is to reduce network-wide costs while preserving conservative security margins and practical signing on constrained devices.
- Produce a BIP, test vectors, and a constant-time reference implementation to measure real costs for the extended circuits and assess whether VOLE-in-the-Head’s implementation complexity is acceptable for Bitcoin consensus.

We accept that these are not foregone conclusions. We could find the tradeoffs of FAEST or its variants to be unacceptable. However, we’re prepared to help do the research to find out. As a starting point, we’ve designed a variant of FAEST that supports watch-only wallets and reusable stealth addresses. Read more about the scheme on [Delving Bitcoin](https://delvingbitcoin.org/t/introducing-naest-watch-only-wallets-and-stealth-addresses-for-post-quantum-bitcoin/3139) and let us know your thoughts!

---

1. With the implementation and design of the signature schemes having bugs/oversights being the caveat.
2. We would also note it is possible to replace AES with SHA-256 in this model, but proving SHA-256 efficiently may require modifying or replacing the QuickSilver-based proof construction.
