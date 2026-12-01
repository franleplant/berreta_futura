---
source_ids:
- what-happens-when-everyone-in-your-company-can-s-4951e022
content_mode: article
label: ARTICLE
---

At Coram, our product designers, product managers and marketers ship code to production. Someone on our finance team built their own app to manage our finances. There are only two truths in any company: the code you ship and what your customers tell you. Everything else is someone's interpretation of one of them. When the person who understands the problem can also change the code, the handoff disappears, and so does a story. A big part of an engineer's job becomes building the agents, safeguards and tests that let everyone else ship. Security starts from one principle: even if my laptop gets hacked tomorrow, Coram should still be secure. A weekly heartbeat of 7 or 8 numbers tells us whether any of it is working.

## Two truths

Think of a company as a black box. The input is what the market tells you: what customers need and what they'll pay for. The output is your product. Most of the time that's code, and now a lot of it is code that AI writes.

Both ends are things you can point to. Every version of your code has a git SHA. Every customer call has a recording.

The rest travels by retelling. A seller tells their manager a story about a deal. The manager tells me a story. Marketing tells one more about what it thinks will happen next. Nobody is lying, but by the time it reaches me, it's mostly storytelling.

So everyone's job is to get from the input to the output as fast as possible, with as few stories in between as you can.

## No handoffs

A marketer who wanted a new page used to file a ticket and wait for an engineer. At Coram, she opens the code and ships it herself. Every handoff adds time and one more interpretation.

If you can't build, you don't belong at Coram. Some people here manage large teams, but they keep their hands on the keyboard, whether they're training a model, running a campaign or writing code. Pretty much every manager at Coram writes code. I always have a few agents running, building things.

I don't ask a manager, who asks another person, what's happening. I go to the person writing the code or listening to the customer.

## Security

More people with access means more ways in. Most of the time, your biggest threat is your own employees. That's not because anyone is malicious, but because they have far more access than any outsider.

In practice, this means two things for us:

- Pretty much nobody has direct access to customer data. A compromised account should only reveal data that isn't that important.
- Agents look for holes in our security 24/7. We run open-source cybersecurity models on our infrastructure and on every endpoint.

I trust my team. But any one of us, including me, can be the way in.

## No waiting

Before AI, people spent a lot of time waiting on each other. Our GTM bot holds everything the company knows about every customer and deal, and anyone can ask it in Slack. Why did we lose a certain deal? About 30 seconds.

AI scores every sales call, so I can see, call by call, whether a rep talked about the customer's pain. Marketing agents search the web for signals, such as a school district getting a new grant. Every email gets personalized.

People make decisions on their own, with more data, without blocking on anyone.

## Speed

The right question isn't "are we moving fast?" It's "are we moving faster than before?"

What used to take 3 months now takes 1. So why can't it take 2 weeks? When someone says a week, I ask why it can't take 2 days. You have to measure progress in days, and ideally in hours.

## The weekly heartbeat

Every week we look at 7 or 8 numbers: meaningful meetings (AI judges which ones count), pipeline generated and which department it came from, how much pipeline moved to the next stage, revenue, hiring, collections against what we expected and burn against forecast.

The hard part is defining what good looks like, and that needs a model of the business. Our sales team spent more than 1,500 hours talking to customers in the last 3 months, about 62 days of nonstop conversation. Is that good? You only know by asking the next question: how many meetings should that have booked, how much pipeline should those have generated, and how much revenue should that pipeline have become.

It takes 6 or 7 months of measuring to learn what good looks like at each step. After that, the job is to beat it every week. A missed number is a code red.

This is also how I delegate. Each leader and I agree on the bar. They push back on some of it, and sometimes they're right. Then they own how to get there.

I learned this the hard way. In Q1 this year, we missed our sales hiring goal by 80%. I had relied too much on one person and had no weekly signal on recruiting. Now we have one.

## Next month's goal this month

Everyone in go-to-market has variable pay, including marketing and product marketing. Each person has a monthly goal, but we push them to hit the goal for 1 or 2 months out.

If marketing hits December's number in October, they're still paid on October's goal, so they've overachieved and make more money. The company wins too: when next month comes, the sales team already has the pipeline it needs.
