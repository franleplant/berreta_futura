---
source_ids:
- fpga-based-hft-simulator-part-3-software-benchma-696df131
content_mode: article
label: ARTICLE
---

We wrote one trading system four times, in C, C++, Rust and Python, and raced the versions on two Windows laptops. C, C++ and Rust tied at about 7.3 to 7.5 microseconds at the median. Their trading logic was only 1.4% to 2.7% of that time. The rest was mostly the Windows network path. Python was the exception: its logic alone took 44% of a 16.2 microsecond total. We refused to quote a single FPGA speed-up, because the hardware and software studies start and stop the clock in different places. On a real exchange, both would be swamped by distance and the path to the exchange, unless you pay to remove them.

## The set-up

Laptop A played the exchange. It sent market-data triggers 2 milliseconds apart over a 1 gigabit cable, each designed to produce one order. Laptop B ran the trading program. All four versions shared one design: the same order book, strategy, risk checks and output, checked against the same reference model. We gave software its best chance on ordinary hardware:

- single thread, no allocation after start-up, no logging on the hot path;
- full optimisation for C, C++ and Rust, and normal CPython;
- a core pinned at high priority, with interrupt batching, power saving and idle states switched off;
- two receive modes, blocking and busy-polling.

Each version ran three times. After warm-up, that left 14,400 orders per version. All 27 runs matched the reference model.

## Results

**C, C++ and Rust are a tie.** Their logic took 100 to 200 nanoseconds, at the limit of what the Windows timer can measure. The differences are smaller than the noise, so we cannot rank them. The choice comes down to other things. Rust gives memory safety at no runtime cost, C++ has the biggest ecosystem in trading firms, and C is the simplest.

**The operating system is the slow part.** Making the C++ logic twice as fast would make the program about 1% faster. The time is in the path the packet takes to reach your code.

**Python is the exception.** Its logic took 7.1 microseconds. Switching off the garbage collector made no difference. It was still the right tool for everything around the hot path: the simulator, the reference model, the decoder and the analysis.

**Busy-polling helps, especially in the tail.** It cut about 1.7 to 1.8 microseconds (around 19%) off the compiled medians and roughly halved the worst one-in-a-thousand cases. The cost is a whole core spinning.

**The round trip is mostly not our code.** For C with busy-polling, the median was 141 microseconds. A program that only bounced packets back took 85.6. Python added about 25 microseconds on top of the compiled languages.

## Hardware beside software

Dividing 7.3 microseconds by 48 nanoseconds gives "150 times faster". We did not say that. The FPGA clock starts when the last byte reaches the chip. The software clock starts only after the network card, driver and operating system have done their work. If anything, that flatters software.

What we can say safely is this. Compiled trading logic alone (100 to 400 nanoseconds) is in the same range as the FPGA's entire pipeline (48 to 120 nanoseconds). The operating system path, about 7 microseconds, is roughly a hundred times bigger than either.

The FPGA is also consistent: a given path always takes the same time. In software, even with busy-polling, the worst one-in-a-thousand latency was 2.3 to 3.1 times the median, and that tail came from the operating system.

## Making software faster

In order of effort:

- **Measure properly.** Use percentiles, never averages, and state where the clock starts and stops.
- **Keep the hot path boring.** Avoid allocation, locks, logging and system calls in the loop.
- **Pin and busy-poll.** This was the biggest software gain we measured.
- **Use tuned Linux.** That means isolated cores, real-time priority, in-kernel busy-polling and hardware timestamps.
- **Bypass the kernel.** DPDK and OpenOnload attack the 7 microseconds directly.
- **Move the hot path into hardware.**

## From a lab bench to a real exchange

Through a normal broker's API, our 48 nanoseconds would be invisible. The internet trip alone is usually measured in milliseconds, and it varies. That is not a criticism of brokers: for strategies holding positions for minutes or months, milliseconds do not matter. In India, retail algorithmic orders go through a broker's approved setup under SEBI's rules either way.

Firms that compete on speed remove that path. They use colocation, direct or sponsored access, the exchange's raw feed, microwave links between venues and 10 or 25 gigabit networking. Light in fibre takes about 5 microseconds per kilometre, about a hundred times our pipeline. All of this is expensive.

Our board would also need to change:

- a TCP session with logon, sequence numbers and heartbeats, instead of UDP orders;
- reading acknowledgements and fills, where our position limit assumed every order filled;
- feed recovery from duplicate lines and re-requests, where our parser only detected gaps;
- many instruments and deeper books;
- new formats and conformance testing for venues such as NSE and BSE;
- complex thinking in software, with the hardware only firing a prepared order.

Our 48 nanosecond floor came from the 4-byte checksum taking 32 nanoseconds to arrive at 1 gigabit. At 10 gigabits it takes about 3.2, and the logic becomes the limit again. The central finding of Part 2 belongs to 1 gigabit Ethernet.

## What we would do differently

- Measure both systems wire to wire with hardware timestamps on the same data. This is our biggest regret.
- Run the software on Linux with isolated cores and kernel bypass.
- Use real market data. In our stress test, 17 of 22 orders took the fast path, but real markets are full of cancels and replaces, which take the slower one.
- Capture millions of hardware orders, not single ones.
- Test damaged frames on the real board. The undo logic was only proven in simulation.
- Fix the order table, where two orders can occasionally collide and one is lost. We count it rather than hide it.
- Randomise the test order and record exact versions. C ran first and showed one odd tail, probably because the laptop was still settling.
- Start on the hardware earlier.

## What I take away

In hardware, the fastest version came from finding 24 nanoseconds of waiting, working early with a way to undo, and then meeting a limit set by Ethernet itself. In software, the operating system took almost all the time. In the real world, distance would swamp both. Speed is rarely about the part you are looking at.

If you are a student thinking about a project like this, build the smallest complete version first, measure it honestly, and only then make it fast.

*This was a university project on synthetic data and an isolated network. It never touched a live market, the strategy makes no claim of profitability, and nothing here is investment advice.*
