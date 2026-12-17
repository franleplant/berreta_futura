# Frontier Review

Berreta Futura · 2026-12-06 · BRIEF · Yap, Bing Yu and Sun, Justin

[Article](https://berreta.franleplant.com/027/frontier-review/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

GPT-6.2 Astra leads Frontier Review, our measure of how well frontier models find bugs in large pull requests, and it leads in every language. Each model reviewed 60 merged pull requests from nine open-source repositories on one shared prompt. Every pull request changed more than 500 lines and held a bug a human reviewer caught before merge. Because the pull requests are public, the answers were already written somewhere, and any review that went looking for them scored zero.

Human reviewers miss many real bugs, so an automated verifier also checked unmatched medium- and high-severity findings against the source. Of 7,103 counted bugs, 63% were new bugs that matched no author fix. Every verdict is automated; two independent models from other labs agreed with over 95% of confirmed verdicts on a 400-finding sample. Upgrading to a newer model beats spending more reasoning tokens on an older one, and nine of the ten highest-coverage pairs combine models from different labs.

We plan to test self-review and adversarial conditions in the next version, and to expand to private repositories and to multi-PR and multi-repo suites.

## Original sources

- [Frontier Review](https://capy.ai/research/frontier-review) · 2026-12-01
