# FPGA Based HFT Simulator, Part 3: Software Benchmarks, Real Exchanges and Lessons

Berreta Futura · 2026-12-14 · KEY IDEAS · Priyanshu Priyank

[Article](https://berreta.franleplant.com/030/fpga-based-hft-simulator-part-3-software-benchma/) · [Issue 30](https://berreta.franleplant.com/030/index.md)

Speed is rarely in the part you are looking at. We wrote one trading system in C, C++, Rust and Python and raced them. The language barely mattered; the operating system took almost all the time. On a real exchange, distance and the path to it would swamp hardware and software alike unless you pay to remove them. Measure it, label it, and do not claim more than the evidence shows.

**C, C++ and Rust are a tie.** Their medians were 7.3, 7.4 and 7.5 microseconds, and the differences were smaller than the measurement noise. The choice comes down to other things: Rust's safety, C++'s ecosystem, C's simplicity.

**The operating system is the slow part.** Trading logic was only 1.4% to 2.7% of the time inside the compiled programs. The other roughly 7 microseconds was the Windows network path. Making the logic twice as fast would make the program about 1% faster. Python was the exception: its logic alone took 7.1 of its 16.2 microseconds.

**Busy-polling pays most in the worst cases.** It cut about 19% off the compiled median and roughly halved the worst one-in-a-thousand latency. A spinning thread is already awake; a sleeping one must be woken, slowly and unpredictably. The cost is a whole core.

**Mismatched clocks make false speed-ups.** Dividing 7.3 microseconds by 48 nanoseconds gives 150 times, but the two clocks start in different places. What holds: compiled logic (100 to 400 nanoseconds) sits in the same range as the whole FPGA pipeline (48 to 120 nanoseconds), and the operating system's path is roughly a hundred times bigger than either.

**Hardware speed only counts when the whole path is fast.** Through a broker's API, the internet trip is measured in milliseconds. One kilometre of fibre costs about 5 microseconds, a hundred times our pipeline. Even colocated, our board would need TCP sessions, order tracking and feed recovery, and its 48-nanosecond floor belongs to 1 gigabit Ethernet.

## Original sources

- [FPGA Based HFT Simulator, Part 3: Software Benchmarks, Real Exchanges and Lessons](https://x.com/PriyanshuP1405/article/2129615872977473876) · 2026-12-06
