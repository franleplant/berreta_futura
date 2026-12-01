# What Happens When Everyone in Your Company Can Ship Code?

By Ashesh Jain

A few years ago, the only people who could change a company's product were its engineers. If you were in marketing and wanted a new page on the website, you filed a ticket and waited for an engineer to get to it.

That's not how Coram works anymore. Our product designers ship code to production. So do our product managers. Our marketing team updates the website themselves. Someone on our finance team built their own app to manage our finances.

![](media/001.jpg)

I've built robots and self-driving cars since 2013. At Lyft Level 5, I built a team of about 70 engineers who wrote every line of code by hand. Today I run Coram, where our AI runs on tens of thousands of cameras.

I want to walk through what changes when everyone can build, including the parts that can go wrong. To do that, you have to start with what a company actually is.

## A company is a black box

If you think about an organization as a black box, it has one input and one output.

The input is what the market is telling you, like what customers need and what they'll pay for. The output is your product. Most of the time your product is code, and now a lot of it is code that AI writes.

![](media/002.jpg)

Both ends are things you can point to. Every version of your code has a git SHA, a short ID that names that exact piece of code. Every customer call has a recording.

So I think there are only two truths in any company. The code you ship, and what your customers tell you. Everything else is someone's interpretation of one of them.

Think about how a deal reaches a CEO. A seller hears a customer and tells their manager a story about the deal. The manager tells you a story about what's happening. Then marketing tells you one more story about what it thinks will happen next.

![](media/003.jpg)

Nobody is lying. But every person in that chain adds their own interpretation, and by the time it reaches you, it's mostly storytelling.

If you accept that, the job of everyone in the company becomes simple. Get from the input to the output as fast as possible, with as few stories in between as you can.

## Why it used to take so many people

Go back to the marketer who wants a new page on the website. In most companies, her request goes into a ticket. An engineer picks it up when they have time, builds it, and ships it.

At Coram, she opens the code and ships the change herself. There's no intermediary anymore.

![](media/004.jpg)

Every handoff between the person who understands the problem and the person who can change the code adds time and one more interpretation. When the same person can do both, the handoff disappears.

This is why we say there are managers, but there are no managers. Some people at Coram manage large teams, and that's fine. But you have to know your craft and keep your hands on the keyboard, whether you're training a model, running a marketing campaign or writing code. Pretty much every manager at Coram writes code.

![](media/005.jpg)

It also changes who I talk to. When I want to know what's happening, I don't ask a manager, who asks another person, who asks another person. I go to the person writing the code or the person listening to the customer. And because they're in the weeds of their own work, they can double-click and triple-click into any part of it.

I still build too. Everything in my job is extremely boring to me except building, so I always have a few agents running, building things.

If you can't build, you don't belong at Coram.

## So what do the engineers do?

If designers, product managers and marketers can all ship code, the engineers don't disappear. Their job changes.

At Coram, a big part of an engineer's job is building the agents, safeguards and tests that let everyone else in the company ship code to production.

![](media/006.jpg)

## What happens if someone's laptop gets hacked?

When everyone can ship code, the obvious worry is security. More people with access means more ways in.

A lot of bad cyber attacks start the same way. Someone clicks a link in a phishing email, or installs the wrong thing on their laptop. Now an attacker is on that laptop, and they can reach everything that laptop is connected to.

Most of the time, your biggest threat is your own employees, not outside attackers. Not because anyone is malicious, but because employees have far more access than any outsider. One small compromise there can open everything up.

So we start from one principle. Even if my laptop gets hacked tomorrow, Coram should still be secure.

People call this zero trust. In practice, it means two things for us:

1. We keep everyone's access very limited. Pretty much nobody has direct access to customer data. If someone's account does get compromised, it should only reveal data that isn't that important.
2. We have agents looking for holes in our security 24/7. There are now open-source models built for cybersecurity, and we run them on our infrastructure and on every endpoint, all the time.

![](media/007.jpg)

I trust my team. But any one of us, including me, can be the way in.

## What happens to all the waiting?

Before AI, people in a company spent a lot of time waiting on each other. I need an answer, so I message a colleague. They get back to me when they get to it. Only then can I make the decision.

We built what we call a GTM bot (go-to-market bot) to remove that wait. It holds everything the company knows about every customer and every deal in one place, and anyone can ask it a question in Slack. If you ask me why we lost a deal with a certain customer, I can give you the answer in about 30 seconds.

![](media/008.jpg)

It goes further than answering questions. On the sales team, AI scores every call. I can pick any rep and see, call by call, whether they talked about the customer's pain, and what they could have done better, like asking about the customer's budget cycle or a specific project timeline. Then I can go and listen to the call myself.

In marketing, agents search the web all the time for signals. For example, every time a school district gets a new grant, we want to know about it. Every email we send gets personalized for the person reading it.

All of this does the same thing. People can make decisions on their own, with a lot more data than they had before, without blocking on anyone. To get there, you have to build tools that index the entire company's knowledge, all the time.

## How fast is fast?

"Are we moving fast?" is not the right question. The right question is, are we moving faster than we were before?

Once you've worked in an industry long enough, you have a sense of how long things should take. Then you try to beat that consistently, by a big margin, and then beat it again.

What used to take 3 months now takes 1 month. So now we ask, why can't it take 2 weeks? Next time we'll ask why it can't take a week. When someone tells me something will take a week, I ask why it can't take 2 days.

![](media/009.jpg)

If somebody uses the word "weeks," I get indigestion. Months is an alien concept to me. You have to measure your progress in days, and ideally in hours.

## How do you know any of this is working?

If everyone is shipping and nobody is waiting, you need another way to see the whole company. For us, that's a weekly heartbeat.

Every week, we look at the 7 or 8 numbers that matter most for the company:

1. Meaningful meetings, meaning how many new customers we talked to. We don't count meetings for the sake of meetings, so we have AI that judges which ones were meaningful.
2. Pipeline generated, and which department it came from.
3. How much of that pipeline moved to the next stage.
4. Revenue.
5. Hiring, meaning whether we hit the goal and how many people started.
6. Collections, meaning how much money we should have collected that week and how much we did.
7. Burn, meaning how much we forecast we'd spend and how much we spent.

![](media/010.jpg)

The hard part is defining what good looks like, and for that you need a model of the business. If Coram has to grow a certain amount in the next 6 or 12 months, how many new customers should we meet each day? If you can't answer that, your business is flying blind. Is 2 meetings a day good enough, or 300?

Take one number. Our sales team has spent more than 1,500 hours on the phone with customers in the last 3 months. That only counts time spent talking, not dialing or waiting. 1,500 hours divided by 24 is about 62 days of nonstop conversation.

Is that good or bad? You only know by asking the next question. Out of that much talk time, how many meetings should they have booked? Out of those meetings, how much pipeline should they have generated? And out of that pipeline, how much revenue?

![](media/011.jpg)

You have to measure your business for 6 or 7 months to figure out what good looks like at each step. After that, the job is to beat it every week. When a number is off, it's a code red. What happened? Why did we miss?

This is also how I delegate and still have visibility. It starts with agreeing with each leader on what good looks like, meaning the goals, expectations and bar. For example, everyone on our marketing team has to use an insane amount of AI and run 3 projects in parallel. The leader pushes back on some of it, and sometimes they're right. Once we agree, they own how to get there, and the heartbeat tells me every week whether they're on track.

I learned this the hard way. In Q1 this year, we wanted to hire a lot of sales reps, and we missed that goal by 80%. I had relied too much on one person to figure out everything, and I had no weekly signal on how recruiting was going. Now we have one. If you only check in after 3 months, the miss has already happened. You want to know in a week.

## Hit next month's goal this month

Everyone in go-to-market at Coram has variable pay, including marketing and product marketing. Each person has a monthly goal, but we always push them to hit the goal for 1 or 2 months out.

So if I'm working with our marketing team, I ask, what's your December goal? OK, let's hit December in October. How do we do that?

They're still paid on the October goal. So when they hit December's number in October, they've overachieved, and they make more money.

![](media/012.jpg)

The company wins too, because the timing lines up. If marketing generates next month's pipeline this month, the sales team already has it when next month comes. They hit their goal because the work that feeds it was done early.

Then every week, the heartbeat tells us whether we're on track. Rinse and repeat.

## So what happens?

Ultimately, everything you ship is a piece of code or a piece of hardware. And everything you learn comes from what customers tell you.

When everyone in a company can build, the distance between those two things gets very short, and there's a lot less storytelling in between.
