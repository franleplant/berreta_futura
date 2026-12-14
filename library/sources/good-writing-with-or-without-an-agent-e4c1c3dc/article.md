# Good writing, with or without an agent

By Addy Osmani

**Good writing is something only you can write: your perspective, your experiences, your passion for something. If you don't have these, no amount of polish from agents will save it.**

Writing is fundamentally a human endeavor.

We can use tools and AI agents to help, but the important parts are always yours. When I started using agents for my own writing, I leaned on them heavily for ideation and outlining. Then I used them as an adversarial editor, to tell me where a draft could improve, and as a technical reviewer. Later, when the models got better, I tried them for full generation. It was okay. But unless you have something unique to actually say, agents won't help:

If you had an empty afternoon, you could ask Claude to write an essay on what makes good writing, and you would get a clean, grammatically correct response. Someone else who asks the same question would get much the same response. **If all you contribute is the prompt, your content is no different than anyone else's.** A compelling article is something only you can write.

I think full generation in a way that really feels human is still a way off. The models keep improving and so does their writing (as you've seen with Opus 5.5 and friends), but you still see AI patterns in it today. That doesn't mean it hasn't gotten significantly better. It has. But a human reader can still pick up certain words or sentence constructions that don't quite land the way they ought to.

This year I've also spent a lot of my time trying to get agents to write better (whether it's with models/skills/context/prompts), and what surprised me is that the mechanical part of writing is the easiest.

I can tell a model to "make a draft less formal", "rewrite it for someone who's a deeper expert", or "write in ASD-STE100 (Simplified Technical English)" and I'll have a decent version in a minute. The hard part is the stuff a model can't do: capture what your personal experience was, the numbers you measured, the things you messed up, the beliefs you're willing to defend in public. Without that, your sentences are well written but meaningless.

I still use AI as a collaborator constantly. It helps me figure out what my perspective is, gather and synthesize research, refine a broad topic into something I can argue, and get started so I'm not looking at a blank page. But at the end of the day, **you still need a human to shape the final clay.**

AI can't tell you who you're writing for, what you think, or why people should read your article. In the end, I think good writing is useful, clear, and yours, and only the last of those is out of reach for a model.

## Useful

**Write for one person you can picture.** A piece written by you, to a specific audience: a specific set of people, at a specific point in their lives, in a specific set of roles.

It might be the engineer who's been writing software for three years and now wonders if they're keeping up well enough with AI. It might be you, back when you thought that you'd never write well enough for others to take your words seriously.

This is not hypothetical: you are, right now, writing. So you're making decisions. What's the best way to explain this stuff? What words should I use? Where should I start? Does this joke land? All these decisions get softer when you write to everyone. You end up helping someone at one end of the bell curve who needs clarity while frustrating someone at the other end who knows all that stuff already and is missing something subtler.

Writing with deliberate direction helps you, and it helps your reader, see which part you need to land on.

**Once you know who they are, work out what they bring.** The reader has something in their head as they sit down to read. Some of it's correct, some of it's stale and needs replacing, and some of it's a misconception that you're writing to correct.

**You're always answering two questions: what context does the reader already have, and, crucially, what context do they need?**

The piece lives in the gap between those. This is the main place writers of technical material fail in a first draft. They go straight from the question they want to answer to the answer they want to give, completely skipping what the reader actually knows already.

**Your piece should center on a single thing, stated in a sentence, ideally somewhere close to the beginning.**

(Even now you may feel an internal twitch that says "I should start with the bigger picture before getting down to specifics." Stick with it anyway.) And state it in a way someone could reasonably argue with. That's the difference between a subject and a claim. A subject lets you talk about everything you know, and you slowly drift. A claim makes you persuade.

> Every successful piece of nonfiction should leave the reader with one provocative thought that he or she didn't have before. Not two thoughts, or five, just one. - William Zinsser, *On Writing Well*

The claim should be one only you could make. I have a rubric for checking my paragraphs. Ask yourself: "could I copy and paste this paragraph into someone else's article about the same topic?" If the answer is yes, no matter how well written, it's fluff. Trim it down to the unique, original, worth-reading parts: your measurement, your anecdote, your counterargument, your change of mind.

**If your entire draft is fluff, you have a content problem, not a writing problem. Every sentence needs to earn its place.**

Most of the time, fluff isn't a matter of too little content; it's a matter of the writer deciding the piece needs to be longer than the core insight, or the writer imitating some formula they've seen (think intro paragraphs that aren't intros, concluding paragraphs that don't conclude). Trim the fluff; you're better off writing a short, great piece than a long, boring one.

## Clear

Be specific. **You might be wrong, but you can't be unverifiable.**

> Prefer the specific to the general, the definite to the vague, the concrete to the abstract -  Strunk & White, *The Elements of Style*

Don't lean on "studies show" or "experts agree" either.  When you do this, you make the reader trust a source they can't really see. You should either be specific and cite a source or tell your reader it's what you think personally. Similarly, you should be specific when you're referring to humans in situations. For example, "the release slipped" is something that happened. "I slipped the release because I underestimated how much time the migration would take" is a person with reasons and accountability.

If there's no specific person who can be identified, use the word "you." It makes you engage the reader directly.

**Use the plain word, and break the long sentence.**

Short words and single-idea sentences read more easily than long words and sentences that express more than one idea. A simple style is the result of thorough thinking. Ornate prose often indicates that the writer still doesn't have a clear picture of what they are trying to say.

> Never use a long word where a short one will do -  George Orwell, *Politics and the English Language*

Don't use fancy metaphor either. "The connective tissue of the system." "A load-bearing assumption." These are convoluted ways of saying something that can be said simply. "Crucial," "pivotal," and "transformative" are close to useless. They say "this thing is important" rather than saying what happens. Let the reader decide how important it is.

**When editing, flag every passage that you suspect might be superfluous. Then consider whether the piece still works without it.**

If it does, remove it. Hedges are okay, but use them sparingly. Eliminating every "probably" and "I think" makes writing read as though it was written by no one. Some hedging is a sign the writer is uneasy about a claim; eliminate it. If the writer is genuinely unsure, leave it in.

Watch out for two incomplete sentences sitting next to each other. e.g. "The benchmark is saturated. The model still fails in production."

On a fast scan, it reads as an argument. But what is it arguing? What causes what? It's impossible to tell. Try to wedge a word between them: "because," "although," "so." If it doesn't work without you making up the relationship, there isn't a relationship. In this case "although" works. Put it in and you've got something somebody could go and test: the benchmark isn't tracking what ships anymore.

You'll see the same fake reasoning in other kinds of AI-written text and are probably used to "It's not X, it's Y", lists of three and overly generic claims. These end up having the look of an argument you're not actually making and happens to be one of the first things that can catch a reader's eye when reading something an agent wrote, but a human didn't take time to even edit.

## Yours

**People *want* to read opinions, especially well informed ones. Take a stance.**

How do you really feel about topics? If you play both sides your audience is going to see through that and shy away. So tell them what your position is. It's okay to point out any bias you have as well as any doubts or unresolved questions you have. You can then look for the best counter-argument or cede the point.

**Write like you speak. Read your writing aloud. If you wouldn't say it to your peer over lunch, don't write it.**

That's why it's okay to use contractions, "but" at the beginning of a sentence, first person: writing is a two-person transaction. Hiding one of the people throws away half the potential.

> Never say anything in writing that you wouldn't comfortably say in conversation. - William Zinsser, *On Writing Well*

Don't perform, either. No affectation of false erudition, false humility, roughness, or studiedness.

## Making it

**Use the first sentence to invite the second.** Effective openings are often a startling fact, a scene-setting description, a number, a provocative claim, or a leading question. A definition of the topic or an explanation of your intent will not work.

**From there, each paragraph must justify the next.** It should be the answer to the previous question or the setup for the next. To check, cover your writing and see if you can predict the next step. If all your structure is driven by your headings, you've written a list, not an essay.

**End when the thought is complete.** Often bad endings are because the author is returning to summarize a laundry list of things to avoid, be wary of, or be aware of. Other times, it's because the writer is looking for a clever, quotable last line. Good endings often have the author returning to a concrete point from the article, pointing out what remains relevant, and stopping. It might feel abrupt and incomplete, but that's better than vague, corny optimism.

**Rewriting is reorganizing, not smoothing.** Rewriting is moving the third paragraph to the first, deleting the most prideful part of your first draft, and finding the real sentence that's buried in your written one. Smoothing, editing a rough, real sentence into a boring one and polishing away the interesting part of your draft, is not rewriting. Don't just chop, though. Writing that's only been pared down is correct but cold. After you cut, put back the life, the quip, or the picture you might have trimmed.

> Rewriting is the essence of writing well: it's where the game is won or lost -  William Zinsser, *On Writing Well*

Read your writing aloud before you post it. My ear catches what my eye skips over: a plodding paragraph, an out-of-breath clause, three sentences in a row that all have the same sentence structure. **If you stumble on reading it, the sentence is wrong.**

## Getting it on the page

There's more than one way to get from what you think to a finished draft, and asking an agent to write it is only one of them. **Once you know what you want to say, it's often better to just write it yourself.** You'll spend less time than you would asking a model for a draft and then pulling the AI patterns back out of it.

I'm also a really big fan of voice dictation. Talking out loud through a piece is a great way to preserve your own voice and style. I've used this approach on a number of articles. I clean it up afterward, and sometimes I'll have an agent help with that part.

If you do have an agent write a full draft, or the whole thing end to end, I think you'd probably want to spend some time with Pangram.

I kind of love and hate Pangram, because it can take a lot of time to get to a high or even a reasonable score, compared to just writing the thing yourself from the start. I've learned that a few times while tracking its releases. It's not perfect. But it's actually pretty good at telling you whether a piece of writing, overall, is likely to read as human or AI.

What I've seen is that it does pretty well at rewarding a unique perspective and personal stories, so it's been a good check on me to make sure those are in my writing, though not everything is going to benefit from them.

**Take Pangram as a guide, not the end goal.** The end goal is writing that feels authentically human: your values, your stories, your experience. Pangram helps me with that, because if I'm forgetting them or not doing a good enough job, the score calls me out. Yes, there are occasional cases where it flags things incorrectly. I've run into some over time and I've generally emailed the team, but for the most part I think it does a pretty decent job of pointing at the places you could be better. I encourage you to try it.

I've used Pangram on everything from my articles on X, which is why you'll see a Pangram score at the end of many of my articles, to at least one book I'm working on in the background. That one was interesting. I have a version of the book where I didn't use Pangram and one where I did, and the one that does well on Pangram happens to have a lot more personal stories in it. That was exactly what the first version was missing.

Human writing still has a lot of value, and we need to keep it. You don't want a reader a few paragraphs into your article to realize it's heavily AI-generated and think, "Wait, is this person asking me to read slop? Why are they asking me to read slop?"

But there's a silver lining. Comparing the two drafts of my book, what stands out to me most in the second version are the stories that weren't yet in the first. AI models will keep getting better at constructing sentences, and you can use them to help craft those. The rest of whatever you write will still improve the same way my book did: by adding more of you. After all, only you were there.

**Good writing is useful, clear, and yours.**
