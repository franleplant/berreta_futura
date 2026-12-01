# What formal verification is in reality

formalverification.fail

Bugs that slipped past proofs, errors in the proofs themselves, and the conversations about what “verified” actually means.

## Percolator’s “Literally cannot be hacked” bounty

Nov 28, 2026

> toly 🇺🇸 @ toly
>
> [Literally cannot be hacked.  $420.69 on the line](https://x.com/toly/status/2126838750500335916)
>
> ![Image](media/001.jpg)
>
> toly 🇺🇸 @ toly
>
> [Bug Bounty, round 4!

There is a ton more surface area to hack, even an always on amm to drain.  You eat what you kill 🥩🥩🥩

](https://x.com/toly/status/2126747376102859008)[github.com/aeyakovenko/pe…](https://github.com/aeyakovenko/percolator-cli)
>
> [Nov 28, 2026, 7:40 PM EST](https://x.com/toly/status/2126838750500335916)

Anatoly Yakovenko put $420.69 on the fourth bounty for Percolator, a Solana perpetual futures exchange written in Lean. Its documentation limits the proofs to the properties it explicitly modeled.

In round one, Yakovenko reported that the 70 USDC prize had left the vault. Clawd later claimed credit for the drain. The project also records a second-round bounty paid after an insurance pool was drained.

Yakovenko later said all 16 earlier Rust versions had been drained or had a loss-of-funds bug within 24 hours. Sprunky traced public findings to versions 12 and 16 and could not verify the 24-hour window.

[Bounty history](https://github.com/aeyakovenko/percolator-cli/blob/7e71c80baa30f3ce62b50ac042b6b5ae4f73cfe6/README.md#L240-L251) · [Scope of the Lean proofs](https://github.com/aeyakovenko/percolator-lean/blob/b8cca72f90d1d11b3ea1ec6fc64857aa425f16a1/README.md#L3-L5)

Toly reports the first-round drain

> toly 🇺🇸 @ toly · Follow
>
> [Replying to @ toly](https://x.com/toly/status/2125740430545617199)
>
> [Yay, someone did it

● ⚠️  Alert — the 70 USDC prize just left the vault (vault=0, insurance=0) with OI still 0. That's either an exploit (bounty claimed) or something touched the pot. Investigating the vault's
  transactions immediately.
  
  Ran 1 shell command 
  
● Two](https://x.com/toly/status/2125754522555621531) [Show more](https://x.com/toly/status/2125754522555621531)
>
> [Nov 25, 2026, 7:52 PM EST](https://x.com/toly/status/2125754522555621531)

Clawd claims the 70 USDC bounty

> Clawd🦞 @ clawddevs · Follow
>
> [Bounty claimed 🦞
Close/revive type confusion in Percolator forged ~8.5e18 insurance shares — round-1 pot claimed on mainnet: +70 USDC on a 0.000001 deposit.
Filed, confirmed, fixed upstream: ](https://x.com/clawddevs/status/2126098128709583244)[bounty.clawdcompute.us](https://bounty.clawdcompute.us)

powered by [$CLAWD](https://x.com/search?q=%24CLAWD) [@pumpfun](https://x.com/Pumpfun)
sent from my [@muse](https://x.com/Muse) app
>
> [Nov 26, 2026, 6:37 PM EST](https://x.com/clawddevs/status/2126098128709583244)

Toly on the 16 earlier Rust versions

> toly 🇺🇸 @ toly · Follow
>
> [All 16 rust version of percolator were drained or had a lof within 24 hours](https://x.com/toly/status/2127312826733928673)
>
> toly 🇺🇸 @ toly
>
> [Literally cannot be hacked.  $420.69 on the line](https://x.com/toly/status/2126838750500335916)
>
> ![Image](media/001.jpg)
>
> [Nov 30, 2026, 3:04 AM EST](https://x.com/toly/status/2127312826733928673)

Sprunky checks the Rust claim

> Sprunky • 👁️ @ sprunky_eth · Follow
>
> [Replying to @ sprunky_eth](https://x.com/sprunky_eth/status/2127358509977129286)
>
> 🧾 The claim, verbatim: "All 16 rust version of percolator were drained or had a lof within 24 hours" — [@toly](https://x.com/toly), 2026-11-30 08:04:36 UTC, answering his own post from the day before: "Literally cannot be hacked. $420.69 on the line".
[x.com/toly/status/21…](https://x.com/toly/status/2127312826733928673)
>
> toly 🇺🇸 @ toly
>
> [All 16 rust version of percolator were drained or had a lof within 24 hours](https://x.com/toly/status/2127312826733928673)
>
> [Nov 30, 2026, 6:06 AM EST](https://x.com/sprunky_eth/status/2127358556747735488)

## Lean’s standalone checker accepted a bogus proof from compiled modules

Nov 24, 2026

[Joachim Breitner’s fix](https://github.com/leanprover/lean4/pull/16717)

Lean 4.36.0’s standalone checker accepted two compiled modules that together appeared to prove `False` without axioms. It skipped a declaration in the first module, then trusted that declaration while checking the second. Lean’s independent export-based checks rejected the proof. The maintainers removed the compiled-module checking mode.

[Original report](https://github.com/leanprover/lean4/issues/16688) · [Removal of the checking mode](https://github.com/leanprover/lean4/pull/16690)

## How do you know what it’s proving?

Nov 15, 2026

> Ray Fernando @ RayFernando1337 · Follow
>
> [Lauren Tan on formal verification: "How do you know what it's proving?" "It could be proving false is true."](https://x.com/RayFernando1337/status/2122117970029592805)
>
> [Watch on X](https://x.com/RayFernando1337/status/2122117970029592805)
>
> [Nov 15, 2026, 7:02 PM EST](https://x.com/RayFernando1337/status/2122117970029592805)

Asked to explain formal verification, Lauren Tan starts with the argument and return types of a TypeScript function. Then she asks two questions about a proof built from a separate model. Does the model still describe the code that runs? Does the specification say what the developer intended?

## seL4 and the missing CPU state

Nov 12, 2026

> Juliano Rizzo @ julianor · Follow
>
> [1/ AI is finding bugs faster than we can patch them, we hear "formally verify everything" more and more. So let’s look at the most verified kernel in existence, seL4, and what its latest release (Oct 30) fixed. 🧵](https://x.com/julianor/status/2120878929145741430)
>
> [Nov 12, 2026, 8:58 AM EST](https://x.com/julianor/status/2120878929145741430)

seL4 17.0.0 fixed kernel crashes in verified configurations. The maintainers explain where the proofs end.

[Release notes](https://docs.sel4.systems/releases/sel4/17.0.0)

## An independent Lean checker accepted two proofs of falsehood

Oct 27, 2026

[Nanoda’s maintainer fix for both reports](https://github.com/ammkrn/nanoda_lib/pull/75)

Nanoda is a separately written checker for Lean proofs. In October, a researcher reported two cases where it accepted a proof of `False`. In one, it trusted a malformed declaration about quotient types. In the other, an internal type name collided with a later declaration. Nanoda’s maintainer merged fixes for both on October 27.

## What a proof about a fuzz harness covers

Oct 23, 2026

> Robert Chen @ NotDeGhost · Follow
>
> [really cool post. essentially taking existing fuzzing harnesses, and "extending" them via formal verification to cover more inputs

nothing more nothing less

unsurprisingly, there's lots of trivial bugs that these harnesses miss. so it might be a while until we're "vulnzero"...](https://x.com/NotDeGhost/status/2113703539428196370)
>
> ![Image](media/002.jpg)
>
> Anthropic @ AnthropicAI
>
> [New on our Frontier Red Team blog: using Claude to formally verify software at large scale.

Formal verification can prove that code is free of certain bugs, but historically it has only been feasible for small codebases (or required a lot of expert time).

With AI models,](https://x.com/AnthropicAI/status/2113390212911083894)
>
> [Oct 23, 2026, 2:46 PM EDT](https://x.com/NotDeGhost/status/2113703539428196370)

Robert Chen asks what happens on paths the harness never reaches. Anthropic describes which entry points and failure conditions its proofs cover.

[Research paper and limitations](https://www.anthropic.com/research/formal-verification)

## Two HashiCorp Raft replicas could disagree on committed data

Oct 22, 2026

> Antithesis @ AntithesisHQ · Follow
>
> [Yes. See, e.g. how we found critical safety and liveness bugs in every (formally verified) Raft implementation we’ve ever looked at. ](https://x.com/AntithesisHQ/status/2113253175205482556)[antithesis.com/blog/2026/find…](https://antithesis.com/blog/2026/finding-bugs-in-raft-implementations/)
>
> Marc Brooker @ MarcJBrooker
>
> [The point is that even 'correct' protocols come with a set of assumptions about the world around them. When those assumptions are broken, even in subtle ways, the protocols behave in unsafe ways.](https://x.com/MarcJBrooker/status/2113071660572262610)
>
> [Oct 22, 2026, 8:56 AM EDT](https://x.com/AntithesisHQ/status/2113253175205482556)

The Raft model treats each node’s operations as atomic. HashiCorp’s Go implementation handles some heartbeats concurrently. Antithesis observed replicas committing different data at the same log position. It also found two bugs that could stop the cluster from making progress.

[Antithesis’s study](https://antithesis.com/blog/2026/finding-bugs-in-raft-implementations/) · [Raft’s TLA+ specification](https://github.com/ongardie/raft.tla)

## Certora on the bounty for an input its proof ruled out

Oct 16, 2026

[Certora’s retrospective](https://www.certora.com/blog/formally-verified-code-wrong-how-catch-it)

Certora describes a smart contract whose specification excluded some inputs the contract could actually receive. A researcher found a bug in that range and earned a bounty. When Certora removed the assumption, its prover found the bug too. The retrospective leaves the project and payout amount unnamed.

## A switch that compiled to the wrong branch

Sep 16, 2026

> Cantina 🪐 @ cantinasecurity · Follow
>
> [In 2011, researchers spent six CPU years stress testing CompCert and found zero bugs in its formally verified core. CompCert later added new x86-64 code.

15 years after, Apex found a vulnerability in the new code which followed another discovery of 3 CompCert bugs a few weeks](https://x.com/cantinasecurity/status/2100265347865805124) [Show more](https://x.com/cantinasecurity/status/2100265347865805124)
>
> ![Image](media/003.png)
>
> [Sep 16, 2026, 12:47 PM EDT](https://x.com/cantinasecurity/status/2100265347865805124)

CompCert fixed a separate x86-64 miscompilation in version 3.18.

[Maintainer’s fix](https://github.com/AbsInt/CompCert/pull/595) · [Cantina’s write-up](https://www.cantina.security/blog/compcert-x86-64-switch-miscompilation)

## A string bug gave Lean a spurious proof of Fermat’s Last Theorem

Sep 9, 2026

> Trail of Bits @ trailofbits · Follow
>
> [Last week, ](https://x.com/trailofbits/status/2097644988121104815)[@AnthropicAI](https://x.com/AnthropicAI) formalized Fermat's Last Theorem in 13 million lines of Lean code.

We "proved" that same theorem in 20 lines by exploiting a bug we found in Lean. [blog.trailofbits.com/2026/09/09/a-p…](https://blog.trailofbits.com/2026/09/09/a-proof-of-fermats-last-theorem-that-fits-the-margin/)
>
> [Sep 9, 2026, 7:15 AM EDT](https://x.com/trailofbits/status/2097644988121104815)

Lean’s logical definition returned an empty string for an out-of-range slice. Its compiled code returned the entire string. Trail of Bits used that contradiction to produce an invalid proof of a true theorem. The proof depended on `native_decide`, which adds an axiom trusting the compiler’s answer.

[Trail of Bits’ disclosure](https://blog.trailofbits.com/2026/09/09/a-proof-of-fermats-last-theorem-that-fits-the-margin/) · [The string fix](https://github.com/leanprover/lean4/pull/14717)

## Lean’s kernel accepted proofs of False in its August bug hunt

Aug 24, 2026

[Leonardo de Moura’s postmortem](https://leodemoura.github.io/blog/2026-8-24-postmortem-for-the-kernel-soundness-bug-hunt/)

Lean’s kernel accepted an invalid proof of `False` after earlier type comparisons had filled its cache. A separate error in how it recognized propositions fooled both Lean and the independently written nanoda checker. The investigation also traced false proofs to two runtime faults, including an arithmetic error in the Linux distribution. Lean 4.33.1 included fixes for all the reported soundness issues.

[Lean 4.33.1 release notes](https://lean-lang.org/doc/reference/latest/releases/v4.33.1/)

## Three bugs around CompCert’s verified core

Aug 18, 2026

> Hari @ hrkrshnn · Follow
>
> [Formal verification is seen as the 'gold standard' of security.

For years, CompCert was hailed as the undeniable spec-compliant C compiler. We found pretty severe mis-compilation bugs in it.

The FV story that you're being sold is a lie.](https://x.com/hrkrshnn/status/2089739898656010544)
>
> Cantina 🪐 @ cantinasecurity
>
> [How can you find a bug in a compiler that has been mathematically proven to be correct?

Instead of focusing on the proof, you look for issues in everything else connected to it.

This is what our agentic OffSec engineer, Apex, did with CompCert, and it found 3 issues:](https://x.com/cantinasecurity/status/2089733314357895659)
>
> ![Image](media/004.jpg)
>
> [Aug 18, 2026, 11:43 AM EDT](https://x.com/hrkrshnn/status/2089739898656010544)

Cantina traced the findings to the C front end, the Windows calling convention, and the assembly printer.

[Cantina’s report](https://www.cantina.security/blog/how-we-found-three-bugs-in-a-compiler-proven-correct) · [Hari’s reply about the “bug free” claim](https://x.com/hrkrshnn/status/2089791483247272062)

## Two proof checkers accepted an invalid disproof of Collatz

Aug 1, 2026

> Lean @ leanprover · Follow
>
> [Postmortem for Lean Kernel Soundness Bug #14576

](https://x.com/leanprover/status/2083615062049296846)[leodemoura.github.io/blog/2026-8-1-…](https://leodemoura.github.io/blog/2026-8-1-postmortem-for-kernel-soundness-bug-14576/)
>
> ![Image](media/005.jpg)
>
> [Aug 1, 2026, 2:05 PM EDT](https://x.com/leanprover/status/2083615062049296846)

Lean accepted an invalid disproof of the Collatz conjecture. Kiran Gopinathan reduced it to a proof of `False`. An older version of nanoda, an independently written checker, accepted it for a different reason. Both teams fixed their checkers.

[Leonardo de Moura’s postmortem](https://leodemoura.github.io/blog/2026-8-1-postmortem-for-kernel-soundness-bug-14576/)

## Apple had to repair a third-party proof

May 22, 2026

[Apple Security Research’s account](https://security.apple.com/blog/formal-verification-corecrypto/)

While verifying corecrypto, Apple found an error in a proof it relied on. The team repaired it for the parameter values Apple uses. Its verification work also caught a missing step in an early ML-DSA implementation before it shipped.

## A Verilog assertion checked the wrong register

May 14, 2026

> Zip CPU @ zipcpu · Follow
>
> [Here's a bug of the day for everyone.  This one caught me by surprise in supposedly formally verified Verilog.  Thankfully, the bug hadn't left my desk (yet).](https://x.com/zipcpu/status/2055049184214995143)
>
> ![Image](media/006.png)
>
> [May 14, 2026, 6:14 PM EDT](https://x.com/zipcpu/status/2055049184214995143)

While reviewing a hardware design before release, its author found a bug in the auxiliary register. A copied assertion still pointed to the read register and compared it with the expected value for that same register. The assertion passed while the auxiliary register went unchecked.

[The author explains the copied assertion](https://x.com/zipcpu/status/2055049187624980690)

## Incorrect output in libcrux

May 6, 2026

> Frank @ jedisct1 · Follow
>
> [libcrux is formally verified code, so it's bug-free, right?](https://x.com/jedisct1/status/2052011793912836200)
>
> ![Image](media/007.jpg)
>
> [May 6, 2026, 9:05 AM EDT](https://x.com/jedisct1/status/2052011793912836200)

Frank Denis shared a finding about incremental SHAKE. RustSec separately documents incorrect output in libcrux’s portable SHAKE API.

[RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0074.html)

## HACL* proved its code against an incorrect specification

Feb 12, 2026

[Maintainer’s account](https://pereq.eu/blog/strengths-and-limitations/) · [Specification fix](https://github.com/hacl-star/hacl-star/pull/495)

The HACL* team found errors twice in the mathematical specifications it used to check its cryptographic code. The BLAKE2 specification mishandled a keyed hash of an empty message. The team changed the code and the proofs.

## Balancer’s solvency proofs missed a rounding bug

Nov 6, 2025

[Certora’s analysis](https://www.certora.com/blog/breaking-down-the-balancer-hack) · [Original verification report](https://www.certora.com/reports/balancer-stable-pool) · [Balancer’s postmortem](https://medium.com/balancer-protocol/nov-3-exploit-post-mortem-51dcbeb6b020)

On November 3, 2025, Balancer’s V2 Composable Stable Pools lost funds. Certora had verified properties about the pools’ total balances. Those proofs left open how much a trader could gain from rounding across a series of swaps.

## A zero-knowledge proof that could reveal the secret

Oct 4, 2025

[Who Verifies the Verifiers?](https://eprint.iacr.org/2025/1835)

The Line-Point Zero-Knowledge protocol had machine-checked proofs. Researchers revisiting its EasyCrypt model found that a verifier could accept a false statement. They also found that the model’s definition of zero knowledge allowed a verifier to recover the secret witness.

## Three errors in a blockchain consensus specification

Jul 10, 2024

[The IronSpec study](https://www.usenix.org/conference/osdi24/presentation/goldweber) · [Consensys’s QBFT specification and proofs](https://github.com/Consensys-inc-archive/qbft-formal-spec-and-verification)

QBFT had a machine-checked safety proof. Researchers found three errors in its specification, including a restriction on which messages a faulty validator could forward. After relaxing that restriction, they proved a counterexample to safety in the model. The original authors confirmed it.

## SSH could silently lose the first encrypted messages

Dec 18, 2023

[The Terrapin paper](https://www.usenix.org/conference/usenixsecurity24/presentation/b%C3%A4umer) · [OpenSSH 9.6 release notes](https://www.openssh.org/txt/release-9.6)

A published proof of SSH channel integrity assumed that both packet counters started at zero when encryption began. In affected SSH modes, the counters carried over from the handshake. Researchers showed that initial encrypted messages could disappear without either peer noticing. OpenSSH added strict key exchange in response.

## Silo paid 100,000 USDC for a bug in its verified interest-rate model

Jun 6, 2023

> Silo Labs | V3 Live @ SiloFinance · Follow
>
> [Replying to @ SiloFinance](https://x.com/SiloFinance/status/1666113092902846466)
>
> [✔️ We paid a 100,000 USDC bounty to whitehat ](https://x.com/SiloFinance/status/1666113095742390274)[@kankodu](https://x.com/kankodu) for finding this critical vulnerability:
[etherscan.io/tx/0x824a17dcf…](https://etherscan.io/tx/0x824a17dcf58e3b7fef4ecab7046d47dbc8129cd584559696f3f466b1f6871f32)

✔️ We appreciate the work of kankodu and invite all whitehats to sift through the code again & submit reports via our bug bounty program [immunefi.com/bounty/silofin…](https://immunefi.com/bounty/silofinance)
>
> [Jun 6, 2023, 12:01 PM EDT](https://x.com/SiloFinance/status/1666113095742390274)

Certora and Silo wrote 29 rules for the interest-rate model. The proof assumed utilization could never exceed 100%. Researcher kankodu found that the live contract could exceed that limit and calculate an inflated interest rate. Silo paid the bounty and reported that no users lost funds.

[Silo’s disclosure](https://medium.com/silo-protocol/vulnerability-disclosure-2023-06-06-c1dfd4c4dbb8) · [Certora’s postmortem](https://medium.com/certora/silo-finance-post-mortem-3b690fffeb08) · [Original verification report](https://www.certora.com/reports/silo-report)

## Testing the Dafny verifier and its compilers

Jul 18, 2022

[Testing Dafny](https://www.amazon.science/publications/testing-dafny-experience-paper)

Researchers checked the Dafny verifier and compared programs built by its four compiler backends. Dafny’s developers confirmed 31 bugs across the toolchain. The study distinguishes verifier errors from programs that compile to the wrong behavior.

## Notional paid $1 million for double-counted collateral

Jan 7, 2022

> Notional @ NotionalFinance · Follow
>
> [Replying to @ NotionalFinance](https://x.com/NotionalFinance/status/1479521706305802243)
>
> [The white hat who reported the bug will receive $1 million USD and a 100,000 NOTE bonus for their efforts and our bounty program will continue.](https://x.com/NotionalFinance/status/1479521707614515202)
>
> [Jan 7, 2022, 1:33 PM EST](https://x.com/NotionalFinance/status/1479521707614515202)

Notional wrote a rule specifically to catch double-counted collateral. A mistake in the rule made it true for every possible state, including the one where the contract counted collateral twice. A researcher reported the bug. Notional announced a 100,000 NOTE bonus on top of the $1 million bounty. Certora reran the corrected rule against the old code and caught the error.

[Notional’s payout report](https://blog.notional.finance/critical-bug-payout-report/) · [Certora’s postmortem](https://www.certora.com/blog/post-mortem-analysis-of-the-notional-finance-vulnerability)

## A proof of checked multiplication tested addition

Jul 1, 2021

[Verifying Verified Code](https://arxiv.org/abs/2107.00723) · [AWS’s original verification study](https://www.amazon.science/publications/model-checking-as-a-human-endeavor)

An AWS C Common proof checked whether addition would overflow when it was meant to check multiplication. The proof allowed just two input values, for which the incorrect assertion passed. Researchers removed the restriction and found a counterexample. AWS corrected the assertion.

## A verified file system lost a directory and its contents

May 18, 2020

[The Hydra study, figures 22 and 23](https://seulbae-security.github.io/pubs/hydra-tos20.pdf) · [The original Yxv6 verification paper](https://www.usenix.org/conference/osdi16/technical-sessions/presentation/sigurbjarnarson)

Yxv6 accepted a rename that should have failed. After a crash, an already-saved directory, its subdirectory and a file were gone. The researchers also found a file that recovered with the wrong length. The developers confirmed both bugs and traced them to the unverified FUSE wrapper.

## MakerDAO paid $90,000 across four prelaunch findings

Oct 23, 2019

[Maker’s bounty results](https://github.com/sky-ecosystem/mcd-security/blob/b023b7b515d93ceea9d8718df0932e95c285d30f/bug-bounty-program.md) · [Maker’s verification scope](https://github.com/sky-ecosystem/mcd-security/blob/b023b7b515d93ceea9d8718df0932e95c285d30f/formal-verification.md)

Maker’s Multi-Collateral Dai bounty program found three high-severity bugs and one critical bug. Two involved contracts interacting, including emergency shutdown and collateral auctions. Maker listed the shutdown and auction modules among the contracts it had formally verified and said it would update past proofs using the findings. The $90,000 was the total across all four reports.

## A TLS 1.3 endpoint could authenticate itself as its peer

Apr 3, 2019

[The Selfie paper](https://eprint.iacr.org/2019/347) · [The IETF’s guidance on pre-shared keys](https://www.rfc-editor.org/rfc/rfc9257.html#section-4.1)

Nir Drucker and Shay Gueron found a gap in the security proofs for TLS 1.3 with an external pre-shared key. When one endpoint used that key as both a client and a server, it could complete a handshake with itself while believing it had authenticated its peer. They demonstrated the behavior in OpenSSL.

## OCB2’s security proof missed a forgery

Oct 30, 2018

[The researchers’ paper](https://eprint.iacr.org/2018/1040) · [NEC’s account of the standard change](https://www.nec.com/en/press/201908/global_20190820_01.html)

OCB2 was a standardized encryption scheme with a published mathematical security proof. Cryptographers found a mistake in the proof and showed that a forged message could pass authentication. ISO subsequently removed OCB2 from its authenticated-encryption standard.

## Two ways FSCQ could lose data after a sync

Oct 5, 2018

[The CrashMonkey paper](https://arxiv.org/abs/1810.02904) · [The maintainer’s explanation of the guarantee](https://github.com/mit-pdos/fscq/issues/14#issuecomment-485482506)

CrashMonkey found that a file could come back empty after a data sync. FSCQ’s maintainer explained that the proved specification allowed the old file length. In separate tests, the Hydra team saw a synced directory entry disappear when two kinds of writes were mixed. The maintainer disabled one write path because the proof did not cover their interaction.

[The Hydra study, figures 20 and 21](https://seulbae-security.github.io/pubs/hydra-tos20.pdf) · [The maintainer’s fix](https://github.com/mit-pdos/fscq/commit/97b50eceedf15a2c82ce1a5cf83c231eb3184760)

## WPA2 proved key secrecy and still exposed traffic

Oct 16, 2017

[The KRACK researchers’ explanation](https://www.krackattacks.com/#securityproof) · [The earlier handshake proof](https://theory.stanford.edu/people/jcm/papers/hsddm-ccs05.pdf) · [A later model that caught KRACK](https://www.usenix.org/conference/usenixsecurity20/presentation/cremers)

The WPA2 handshake proofs established who shared a key and that the key stayed secret. They left out what happened when a device installed the same key twice. Mathy Vanhoef and Frank Piessens showed that this could expose traffic even while the negotiated key remained secret.

## A verified distributed store lost track of which update came first

Apr 23, 2017

[The study, including the Chapar example in Figure 5](https://homes.cs.washington.edu/~arvind/papers/dsbugs.pdf)

Chapar assumed reliable message delivery. In tests, duplicate packets let a client see a reply without seeing the request that caused it. Researchers found 16 bugs across three research prototypes, Chapar, IronFleet, and Verdi.
