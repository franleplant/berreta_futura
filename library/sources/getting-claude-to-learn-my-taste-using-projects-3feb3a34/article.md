# Getting Claude to learn my taste using Projects

By Dan Fein · X

When I tell Claude to cut the last five seconds of a video, I really mean end it as soon as the point's been made. A lot of my notes are like that. I type way less than I mean, so my actual taste is at least one level below whatever I sent. I wired up the [Claude Projects](https://claude.com/resources/articles/projects-redesigned) I already work in to also learn from those notes, and the first drafts keep getting closer to mine. Here's how you can do the same, and most of it is one prompt you can paste in.

Taste is really hard to hand off because it's a ton of small reactions that I can't really sum up as a reusable skill. People say AI has no taste and maybe that's true, but taste is personal anyway so I just want a model that learns mine. I'm not trying to make Claude sound less like Claude, I just want more of me in there.

Peter Paul Rubens ran a big studio where assistants painted a lot of the work and then he came in at the end for the faces and hands and finishing touches. His best assistant was Anthony van Dyck, who got so good at painting like Rubens that experts still argue over who painted what. Claude already runs my workshop, so I'm basically trying to make it my Van Dyck.

I want a first draft that already feels like I made it by the time I step in for the faces and hands. I track that with two numbers: rounds to approval (how many passes a piece takes before I sign off) and nits per round (how many edits I make in each pass).

## First, let the notes to Claude pile up

This part is just your day to day. There's nothing new to set up, but it might mean reshaping how you prompt. I talk to Claude in the projects I already work in. In a project you start one conversation, and the project's coordinator hands the work out to parallel threads that you can steer and give notes to, as granularly as you want.

All of it stays in that one project, including threads from months ago. That's every note and nit I've shared to get content from first draft to final draft, and Claude works with all of that in view, so it remembers what I've said before. If your project is still new, keep working in it for a few pieces of content and the notes will pile up on their own.

Because Claude already has all that context, my notes have gotten wider over time. The models got better too, so Claude doesn't need every nit spelled out. That's the reshaping. I don't want surgical fixes anyway, or I'll be there all day. I'm picky. So now I give Claude the bigger point behind the note and a few words on why, and it fixes what I flagged plus anything else like it. I call that **neighbor fixing** and most of it is just how you phrase the note:

- The padding in this cell is off. → Can you fix the padding across all the cells?
- This sentence is too punchy. → Can you smooth out the punchy sentences throughout?

(I gave Claude that punchy note on a draft of this article.)

![](media/001.jpg)

## Then, get Claude to learn your taste

This is where those notes pay off a second time. The wider notes already got the current draft right without me fixing every instance by hand. And over time I realized I was giving Claude roughly the same advice across different pieces.

That kind of repeat is a preference, and Claude can spot those on its own and sort out my likes and dislikes without me pointing them out. So the pieces are all there: the notes, the repeats, the clusters they form. But nobody wants to dig through months of threads to find them, and you shouldn't have to tag a note as taste while you're making it. You just give your fixes as usual, and the taste comes through on its own. Setting it up was mostly me telling Claude that I wanted it to learn my taste, and it figured out the rest.

You can do the same. Here's the prompt to paste into any project with some history:

> *Go back through everything in this project, including the main chat, every thread, and every piece of feedback I've given. Look for notes that repeat across different kinds of work and skip the one-offs. If a note is a fixed rule rather than taste, keep it in memory instead of turning it into a principle. For each pattern, write the principle underneath it in a sentence or two, tell me which kind of work it belongs to, and show me the notes behind it. Once I approve one, test it blind against drafts I already approved, and if it passes, write it into a skill for that kind of work, or a general one if it holds across everything, and keep a one-line pointer to it in memory. If a draft I approved shows a principle working, save it in that skill as an example to check new drafts against. Then rerun this once a week as a scheduled task. We can call this the Van Dyck loop, after Rubens/Van Dyck.*

In short, Claude reads back through your project's chats and threads, pulls out the notes that repeat, and turns them into principles that describe the feeling you're after, not the steps to get there. Then it tests each principle to see if it actually works, and if it does, it saves it to a skill.

Don't skip the blind test, since a principle can look great on the notes it came from and still make the next drafts worse. Claude makes drafts from old briefs with and without the principle and grades them against examples you approved, without knowing which is which.

From there it keeps learning alongside your project's normal work. The more you work, the more chances Claude has to spot patterns and sharpen its principles and its sense of your taste. The small improvements add up and ideally you give fewer notes as you go.

One thing to watch as principles stack up: they should guide, not prescribe. Principles written as instructions work like a stencil, stamping out roughly the same draft every time. When they describe what you're after instead, Claude has room to make something new that still feels like you.

## What to expect

It's still early, but Claude is starting to get me a little more each week. I work in projects a lot, so there's plenty for it to learn from, and your mileage may vary. Still, it's the closest any AI has come to understanding my taste without me spelling it out. I just do my normal work. I've also been surprised that Claude finds patterns I wouldn't have written down myself.

It's not Van Dyck yet, but the first passes keep getting closer to mine.
