# FPGA Based HFT Simulator, Part 3: Software Benchmarks, Real Exchanges and Lessons

By Priyanshu Priyank

*My final-year project, part 3 of 3: the same system in C, C++, Rust and Python, what would change on a real exchange or broker, and an honest look at what we got wrong*

This is Part 3 of 3 on my final-year engineering project, the FPGA Based HFT Simulator: a complete trading system built inside an FPGA chip.

- **Part 1** explained tick-to-trade latency, showed what real Nasdaq messages look like, and walked through every stage of the hardware pipeline.
- **Part 2** showed how we measured it and took it from 120 nanoseconds to 48, and why 48 is the floor for our design.
- **Part 3 (this one)** does three things. First, the software side of the project, which is the part I personally worked on most: the same trading system written in four languages and raced on two laptops. Second, what would actually change if you took a system like ours from a lab bench to a real exchange or a real broker. Third, an honest critique of our own project: what was unrealistic, what we would do differently, and what a better version would look like.

That last part matters to me. It is easy to write about a project as if everything went to plan. Most of what I learned came from the places where it did not.

## 1. Why we built a software version at all

An FPGA result on its own does not mean much. "48 nanoseconds" sounds impressive, but compared with what? The honest comparison is the same trading system, doing exactly the same job, written as a normal program.

So we wrote the trading system four times, from one shared design: in C, C++, Rust and Python. All four read the same ITCH messages, keep the same order book with the same 16,384-slot table and 16-level price ladders, run the same strategy and risk checks, and send the same OUCH orders. Every order from every language was checked against the same reference model. The comparison is between languages and runtimes, not between algorithms.

We also wanted to answer a question that comes up in every trading-tech conversation: which language is fastest? The answer turned out to be more interesting than any of us expected.

## 2. The set-up

Two Windows laptops, connected by a single 1 gigabit Ethernet cable. Laptop A played the exchange. It sent isolated market-data triggers 2 milliseconds apart, each one designed to produce exactly one order, and recorded when the order came back. Laptop B ran the trading program.

We tried to give software its best chance on ordinary hardware:

- **Fair code:** all four programs use one thread, allocate no memory after start-up, read fields at fixed positions and keep their timestamps in memory instead of writing logs on the hot path.
- **Optimised builds:** C and C++ compiled with full optimisation for the exact processor; Rust with full optimisation and link-time optimisation; Python run as normal CPython.
- **A tuned machine:** the program was pinned to one processor core at high priority, and the network card's interrupt batching, its power saving features and the processor's idle states were all switched off.
- **Two receive modes:** blocking, where the program sleeps until a packet arrives, and busy-polling, where it checks for packets in a tight loop and never sleeps. Python also ran with its garbage collector switched off.
- **Enough data:** each version ran three times with 5,000 triggers. We dropped the first 200 orders of each run as warm-up, leaving 14,400 orders per version. All 27 runs passed, with every order matching the reference model.

We recorded two things inside the program: how long the trading logic took (from receiving the packet to having the order built), and the total internal time (from receiving the packet to the send call returning).

## 3. The results

![](media/001.jpg)

*Typical (median) and worst one-in-a-thousand latency inside the program, with busy-polling. The right column is the typical figure when the program sleeps until a packet arrives*

C, C++ and Rust are a tie

Rust, C and C++ landed at 7.3, 7.4 and 7.5 microseconds at the median. Their trading logic took 100 to 200 nanoseconds, which is right at the limit of what the Windows timer can even measure. The differences are smaller than the measurement noise. On this evidence, you cannot rank them.

That surprised people when I showed it. There is a lot of strong opinion online about which language is "the fastest for HFT". For a well-written hot loop that allocates nothing, the honest answer is that it does not matter much. The choice comes down to other things: Rust gives memory safety with no runtime cost, C++ has the biggest ecosystem in trading firms, and C is the simplest.

The operating system is the slow part

Here is the result that changed how I think about trading software.

![](media/002.jpg)

*White: the trading logic. Grey: everything else, mostly the operating system's network path*

In the compiled languages, the trading logic was only 1.4% to 2.7% of the total time inside the program. The other roughly 7 microseconds was the Windows network path: the system call, the kernel's network code, and copying the data in and out.

In other words, if you spent a month making your C++ trading logic twice as fast, the program would get about 1% faster. The time is not in your code. It is in the path the packet takes to reach your code.

Python is the exception

Python's logic alone took 7.1 microseconds, about 44% of its 16.2 microsecond total. Here the language really does matter, because the interpreter does far more work per message than compiled code.

Two details are worth knowing. Switching off the garbage collector made no difference, because the main loop creates almost no new objects. And the Python version already used the usual tricks: pre-compiled struct formats for parsing and the bisect module for the price ladders. Python was still slow, but it was the right tool for everything around the hot path. Our market simulator, the reference model, the measurement decoder and all the analysis were written in Python.

Busy-polling helps, especially in the worst cases

![](media/003.jpg)

*Busy-polling: the program never sleeps, so it never has to be woken up*

Busy-polling cut about 1.7 to 1.8 microseconds off the median for the compiled languages, around 19%, and roughly halved the worst one-in-a-thousand cases. A sleeping thread has to be woken by the operating system when a packet arrives, and that wake-up is slow and unpredictable. A spinning thread is already awake, on a warm core. The cost is a whole processor core running at full speed doing nothing useful most of the time, which is a trade trading firms make happily.

The full round trip

Laptop A also measured the full round trip: from sending the trigger to receiving the order back. For C with busy-polling, the median was 141 microseconds. A program that simply bounced packets straight back, doing no work at all, took 85.6 microseconds. So most of the round trip was the two laptops' network cards, drivers and operating systems, before our code even ran. Python added about 25 microseconds on top of the compiled languages.

## 4. Hardware and software side by side

It is tempting to divide 7.3 microseconds by 48 nanoseconds and announce that the FPGA is 150 times faster. We deliberately did not, and I think the reason is one of the most important lessons in the whole project.

The two numbers start and stop the clock in different places. The FPGA figure starts when the last byte reaches the chip's network interface. The software figure starts only when the program receives the packet, after the network card, driver and operating system have already spent time that the software number does not include. The workloads and measuring tools were also different. A single "speed-up" would combine numbers that do not match.

![](media/004.png)

*Shown for scale only. If anything, the software numbers flatter software, because they leave out time before the program sees the packet.*

What we can say safely: compiled software's trading logic on its own (100 to 400 nanoseconds) is in the same range as the FPGA's entire pipeline (48 to 120 nanoseconds). The operating system's network path, about 7 microseconds, is roughly a hundred times bigger than either. In both cases, the biggest cost was outside the trading decision: the operating system in software, and the position of the Ethernet checksum in hardware.

And there is consistency. Inside the FPGA, a given path always takes the same time. In software, even with busy-polling, the worst one-in-a-thousand latency was 2.3 to 3.1 times the median, and that tail came from the operating system. For a trading system, an unpredictable tail can hurt as much as a slow average. Quant Memo has a page on [reading latency percentiles](https://quantmemo.com/concepts/latency-percentiles-and-tail-latency).

## 5. How to make trading software faster

If you are building trading software rather than hardware, here is roughly what to do, in order of effort.

![](media/005.jpg)

*Each step attacks the operating system path, which is where most of the time goes.*

- **Measure properly first.** Report percentiles (median, 99th, 99.9th), never averages, and state exactly where your clock starts and stops. [HdrHistogram](https://github.com/HdrHistogram/HdrHistogram) is a widely used library for recording latency distributions.
- **Keep the hot path boring.** Allocate everything at start-up, avoid locks, avoid logging and system calls inside the loop, and keep data in fixed-size arrays that fit in the processor's cache.
- **Pin and busy-poll.** Give the hot thread its own core and never let it sleep. This was the single biggest software gain we measured.
- **Use Linux and tune it.** Isolate cores from the operating system's scheduler (the isolcpus boot option), set the hot thread to real-time priority, and switch off power saving. Linux also lets you busy-poll inside the kernel's socket layer and take hardware timestamps from the network card, which we could not do on Windows.
- **Bypass the kernel.** Kernel-bypass libraries such as [DPDK](https://www.dpdk.org/) and OpenOnload let your program read packets directly from the network card, skipping the operating system's network code entirely. This attacks the 7 microseconds directly. Quant Memo explains [kernel bypass networking](https://quantmemo.com/concepts/kernel-bypass-networking).
- **Move the hot path into hardware.** FPGA network cards run the fastest part of the system as a circuit, which is what our board did.

## 6. From a lab bench to a real exchange

Everything in our project ran on a desk: a laptop pretending to be Nasdaq, one cable, synthetic data. That was the right choice for a student project, because it let us test every message type, inject damaged frames, and check every order. But it is worth being clear about what would change if you tried to trade for real, because almost everything around the chip would.

Connecting through a normal broker

The most common way an individual or a small team trades algorithmically is through a broker's API. Your program sends an order over the internet to the broker's servers. The broker runs its own risk checks, then forwards the order to the exchange through its own connection. Market data usually comes the same way, often as a summarised feed rather than every single order book change.

On that path, our 48 nanoseconds would be invisible. The internet trip alone is usually measured in milliseconds, tens of thousands of times longer, and it varies from moment to moment. The broker's risk system, the data feed's own delays and the distance to the exchange all sit on top. Building a nanosecond trading engine and then sending its orders through a retail API is like fitting a racing engine to a car and then driving it in city traffic.

That is not a criticism of brokers. For most strategies, which hold positions for minutes, days or months, milliseconds do not matter at all. It just means hardware speed only pays off when the rest of the path is fast too. In India, algorithmic orders from retail clients also have to go through a broker's approved setup under SEBI's rules, so the broker sits in the path either way.

![](media/006.jpg)

*Our lab set-up compared with the two ways a real trading system reaches an exchange. On the broker path, the chip's speed is lost in everything around it.*

What firms do instead

Firms that compete on speed remove as much as possible of that path:

- **Colocation.** They rent space for their servers inside the exchange's own data centre, so the cable to the exchange is metres long instead of kilometres. Light in optical fibre takes about 5 microseconds per kilometre, so even one kilometre of fibre is about a hundred times longer than our entire pipeline. Many exchanges give colocated customers equal cable lengths so that nobody wins simply by having a closer rack. Quant Memo covers [colocation and proximity hosting](https://quantmemo.com/concepts/colocation-and-proximity-hosting).
- **Direct access.** Instead of going through a broker's servers, they connect to the exchange as members, or through a broker's direct or sponsored market access, where the broker's risk checks run in fast pre-trade hardware or software right next to the exchange.
- **The exchange's raw feed.** They take the exchange's own full-depth market data feed, delivered inside the data centre, rather than a summarised feed from a vendor.
- **Faster links between exchanges.** Between distant trading venues, some firms use microwave and millimetre-wave radio links, because signals travel faster through air than through glass fibre. That is where the [latency arbitrage](https://quantmemo.com/concepts/latency-arbitrage) races are fought.
- **10 or 25 gigabit networking.** Real systems use much faster links than our 1 gigabit port, on FPGA network cards built for trading.

All of this is expensive. Colocation racks, exchange connections, market data licences and specialised network cards are a serious monthly cost, which is one reason speed-based trading is dominated by well-funded firms.

What would have to change in our design

Even with a colocated rack, our board could not simply be plugged into a real exchange. Here is what would change:

- **Order entry would need a real session.** Our board sent its orders as simple UDP packets. Real exchanges take orders over a managed session, for Nasdaq OUCH that is a TCP-based protocol with a logon, sequence numbers and heartbeats. Running TCP in hardware is much harder than UDP, and it is a big part of what commercial FPGA trading cards provide.
- **The board would have to listen to its own orders' fate.** Exchanges reply with acknowledgements, rejections and fills. Our board did not read them: its position limit simply assumed every order filled, which is safe but crude. A real system tracks every order's state.
- **Market data would need recovery.** Real feeds usually come as two identical copies on separate lines, so a packet lost on one can be taken from the other, plus a way to re-request missing packets. Our parser detected gaps but could not recover from them.
- **Many instruments, deep books.** We traded one stock with 16 price levels per side. A real system follows hundreds or thousands of instruments, which needs more memory, likely the faster external memory on the card, and a better table design than ours.
- **Different exchanges, different formats.** ITCH and OUCH are Nasdaq's protocols. Indian exchanges such as NSE and BSE use their own formats, so the parser and order builder would be rewritten for each venue, and the system would have to pass the exchange's conformance testing before trading.
- **Real strategies are not this simple.** A real strategy is far more complex than "buy below $150". A common design in industry is to keep the complicated thinking in software, which pre-computes prices and thresholds, and let the hardware only do the last, simple step of firing a prepared order when a condition is met.
- **The 48 nanosecond floor would move.** Our floor came from the 4-byte checksum taking 32 nanoseconds to arrive at 1 gigabit per second. At 10 gigabits, those 4 bytes take about 3.2 nanoseconds, so the checksum stops being the bottleneck and the logic becomes the limit again. The central finding of Part 2 is real, but it belongs to 1 gigabit Ethernet.

## 7. What we would do differently

Looking back, here is my honest list. Some of it was the right trade-off for a two-semester student project. Some of it we would simply do better next time.

- **Measure both systems the same way.** Our biggest regret is that the hardware and software studies measured different spans, which is why we refused to quote a single speed-up. With a network card that adds hardware timestamps to every packet, both could be measured from wire to wire on the same market data.
- **Run the software on Linux, at its best.** Windows laptops with standard sockets show a typical software stack, not the best one possible. The fair comparison is Linux with isolated cores and kernel bypass.
- **Use real market data.** Everything ran on synthetic data. Replaying a real Nasdaq sample day would tell us what share of real orders would take v3's 48 nanosecond fast path. In our stress test it was 17 of 22, but real markets are full of cancels and replaces, which take the slower path.
- **Measure millions of orders on the hardware.** The logic analyser captures single orders. Hardware timestamps on every order would give a real distribution over millions.
- **Test damaged frames on the real board.** A normal network card always sends a correct checksum, so the undo logic was only proven in simulation. A sender that can inject bad checksums would close that gap.
- **Fix the order table.** In our simple table, two orders can occasionally land in the same slot and one is lost. We count it rather than hide it, but a better design (where each slot can hold several orders) would remove the problem.
- **Run the software tests in a random order, and record everything.** C ran first in our benchmark and showed one odd tail result, probably because the laptop was still settling. Randomising the order and recording the exact processor, memory and compiler versions would have made the results stronger.
- **Start on the hardware earlier.** Getting the board, its network chip and the test network working took longer than we planned. Much of the latency work happened in the final months because of it. If I did it again, I would get one simple packet through the real board in the first few weeks, before building anything clever.

## 8. What I take away from the whole project

I came into this project expecting it to be about writing fast code. It turned out to be about something else.

In hardware, the fastest version came from finding 24 nanoseconds of waiting, working early with a way to undo, and then realising that Ethernet itself had set a limit we could not beat. In software, the language barely mattered, because the operating system took almost all of the time. And in the real world, both would be swamped by distance and the path to the exchange, unless you pay to remove them.

The common thread is that speed is rarely about the part you are looking at. It is about knowing exactly where every nanosecond goes, measuring before changing anything, and being honest about what each number really means. Questions from our project reviews kept pushing us back to that: measure it, label it, and do not claim more than the evidence shows. That habit is the most useful thing I am taking from this project into quant work, where the gap between a backtest and live trading is the same kind of gap.

If you are a student thinking about a project like this, my advice is simple: build the smallest complete version first, measure it honestly, and only then make it fast.

## 9. Resources

- **Measuring latency:** [HdrHistogram](https://github.com/HdrHistogram/HdrHistogram) for recording distributions, and Quant Memo's page on [latency percentiles and tail latency](https://quantmemo.com/concepts/latency-percentiles-and-tail-latency).
- **Faster networking in software:** [DPDK](https://www.dpdk.org/) for kernel bypass, and Quant Memo on [kernel bypass networking](https://quantmemo.com/concepts/kernel-bypass-networking).
- **The real-world side:** Quant Memo on [colocation](https://quantmemo.com/concepts/colocation-and-proximity-hosting), [latency arbitrage](https://quantmemo.com/concepts/latency-arbitrage), [kill switches and risk gateways](https://quantmemo.com/concepts/kill-switches-and-risk-gateways) and the [HFT arms race](https://quantmemo.com/concepts/hft-arms-race-argument).
- **Market structure:** Larry Harris's book Trading and Exchanges is still the best single introduction to how exchanges, brokers and order books fit together.
- **Exchange formats:** Nasdaq's [ITCH 5.0 specification](https://www.nasdaqtrader.com/content/technicalsupport/specifications/dataproducts/NQTVITCHspecification.pdf) and its free [sample market data](https://emi.nasdaq.com/ITCH/Nasdaq%20ITCH/) are the best way to start building your own order book.

That is the end of the three parts on the FPGA Based HFT Simulator. Thank you for reading all three parts. If you build something along these lines, I would genuinely like to hear about it.

*Disclaimer: This article describes a university engineering project, built and tested on synthetic market data on an isolated test network. It was never connected to a live market, the trading strategy is a test strategy with no claim of profitability, and nothing here is investment advice.*

Written by Priyanshu Priyank, founder of Quant Memo and Fund Manager and Quant Portfolio Manager at 16 Alpha. Follow on X at [@PriyanshuP1405](https://x.com/PriyanshuP1405) and find free quant articles, interview questions and tools at [quantmemo.com](https://quantmemo.com/).
