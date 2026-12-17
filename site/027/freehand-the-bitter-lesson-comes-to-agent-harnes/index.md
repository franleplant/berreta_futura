# Freehand: The Bitter Lesson Comes to Agent Harnesses

Berreta Futura · 2026-12-06 · BRIEF · Zezi Zeng, Yuke Zhao, Muzhao Tian, Yifan Yang, Qi Dai, Bei Liu, Kai Qiu, Bohan Zhuang, Jihua Zhu, Chong Luo

[Article](https://berreta.franleplant.com/027/freehand-the-bitter-lesson-comes-to-agent-harnes/) · [Issue 27](https://berreta.franleplant.com/027/index.md)

We've built Freehand, a harness that gives the model a shell, its own memory, and a meter, and lets it decide everything else. Its prompt is about 200 words and describes only the runtime. It has one tool, bash, whose timeouts the model sets, and a conversation history the model prunes itself. Across five domains and three frontier model families, it outscores the first-party harness of every model (Codex, Claude Code, and Gemini CLI) in all 11 settings, by 5.1 points on average at 49% lower cost, and runs fastest on average.

Every preset a harness adds is a decision made before the model has seen the task. For weaker models such presets are a crutch; for frontier models they become a cage. On Terminal-Bench 4, the first-party harness still leads Freehand by 5.1 to 6.7 points on all three lower-tier models. On all three frontier models the order reverses, and Freehand leads by 2.5 to 7.6.

As models grow stronger, the best harness is the one that decides the least. Lower-tier models still benefit from presets.

## Original sources

- [Freehand: The Bitter Lesson Comes to Agent Harnesses](https://microsoft.github.io/FreeHand/)
