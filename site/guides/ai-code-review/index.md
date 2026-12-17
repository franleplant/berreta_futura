# AI code review

How teams at Anthropic, Astryx and Uber decide which pull requests need a person, cut false positives and measure the cost of a review.

[Reading guide](https://berreta.franleplant.com/guides/ai-code-review/)

## [Which pull requests need a human reviewer?](https://berreta.franleplant.com/guides/ai-code-review/#triage)

Start with the cost of a mistake. A spelling fix and a change to the release process deserve different levels of scrutiny. Anthropic separated the rules for approving a change from the model that reviews it. The team tracked reverts as the volume of changes rose. At Astryx, the breakthrough was giving the reviewer a written specification to check.

- [Our PRs doubled every 45 days. Here's how code review kept up.](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/) · [Markdown](https://berreta.franleplant.com/030/our-prs-doubled-every-45-days-here-s-how-code-re/index.md)
- [Automating reviews: how Astryx learned to trust agent PRs](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/) · [Markdown](https://berreta.franleplant.com/030/automating-reviews-how-astryx-learned-to-trust-a/index.md)

## [What makes an automated review worth reading?](https://berreta.franleplant.com/guides/ai-code-review/#noise)

A correct comment can still waste time. Uber’s uReview team treated irrelevant feedback as a false positive. It generated candidate comments, then graded, combined and suppressed them before posting. One useful measure is the share of posted comments that engineers act on. Pair it with an audit of defects that reviewers missed.

- [uReview: Scalable, Trustworthy GenAI for Code Review at Uber](https://berreta.franleplant.com/011/ureview-scalable-trustworthy-genai-for-code-revi/) · [Markdown](https://berreta.franleplant.com/011/ureview-scalable-trustworthy-genai-for-code-revi/index.md)
- [How the Claude Code team does code review](https://berreta.franleplant.com/018/how-the-claude-code-team-does-code-review/) · [Markdown](https://berreta.franleplant.com/018/how-the-claude-code-team-does-code-review/index.md)

## [How much does a review cost?](https://berreta.franleplant.com/guides/ai-code-review/#cost)

Count every round on the same pull request. A cheaper first pass can cost more overall if it triggers repeated follow-ups. One team cut its average cost per review from $2.43 during its two most expensive weeks to $0.77. It changed both the reviewer’s code and the model settings, then checked whether it still caught real problems.

- [Cutting Our Inference Bill by 68%](https://berreta.franleplant.com/017/cutting-our-inference-bill-by-68-by-being-obsess/) · [Markdown](https://berreta.franleplant.com/017/cutting-our-inference-bill-by-68-by-being-obsess/index.md)
- [Addressing the code review bottleneck](https://berreta.franleplant.com/020/addressing-the-code-review-bottleneck/) · [Markdown](https://berreta.franleplant.com/020/addressing-the-code-review-bottleneck/index.md)
