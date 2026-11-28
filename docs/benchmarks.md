# Khipu Benchmarks

How fast Khipu is, measured honestly against Python, Node, C and Rust, including where it loses.

## What is measured

Every benchmark in `benchmarks/` is written five times: Khipu, Python, JavaScript (Node), C and Rust. Each version uses the same algorithm, the same inputs and prints the same answer. `benchmarks/suite.json` lists them with two input sizes:

- **Cold start** uses a small input, where start-up time matters. This is what a short script feels like.
- **Sustained** uses an input large enough that start-up is a small share of the time, and gives Node's JIT time to warm up. This is what a long-running program feels like.

| Group | Benchmarks |
|---|---|
| CPU | recursive and iterative Fibonacci, a plain loop, nested loops, prime sieve, matrix multiplication, Mandelbrot |
| Functions | call overhead, closures, local variables, global variables, record field access, struct field access |
| Collections | building and summing a list, creating records |
| Strings | interpolation, joining and measuring strings |
| Start-up | an empty program |

## Method

- **Median, not best.** Cold runs take the median of 21 runs, sustained runs the median of 5. The fastest and slowest runs are reported next to each median as the spread.
- **Start-up is included** in every time, because that is what a user waits for. The empty-program benchmark shows how much of each time is start-up alone.
- **Peak memory** is the highest resident memory of the process, read from the operating system for every run.
- **Interleaved order.** Each round runs the languages in a shuffled order, so heat or background activity drifting during a run does not favour one language.
- **One warm-up run per program is discarded.** macOS checks every newly built executable the first time it launches, which would otherwise add tens of milliseconds to one run.
- **Absolute times drift.** Long runs heat the machine and it may slow down; interleaving keeps the comparison fair, but expect a few percent of variation between full runs.
- **Answers are checked.** A benchmark only reports times if all five languages print the same answer on every run.
- **Compilation is not timed.** C is built with `clang -O2 -ffp-contract=off` (no fused multiply-add, so floating-point results match the other languages exactly) and Rust with `rustc -C opt-level=3`. Khipu runs its release build, which includes compiling to bytecode at start-up.
- **Parallel uses each language's own way to use every core.** The work is split into 8 independent pieces: Khipu uses `spawn` and a channel, Python a `ProcessPoolExecutor` (separate processes, since threads share one interpreter lock), Node `worker_threads`, C `pthread`, and Rust scoped threads. Start-up of the workers is part of the time.
- **Fair, not identical.** C and Rust use native integers where the answer is a whole number; Khipu, Python and Node use their normal number types. C and Rust stand in for the hardware's limit rather than as a like-for-like competitor.

Run it yourself:

```bash
python3 scripts/bench.py
```

`--quick` runs fewer samples, `--only fib,loop` picks benchmarks, `--cold-only` skips the long runs and `--no-write` leaves the files untouched.

## Results

### Environment

| | |
|---|---|
| date | 2026-11-28T17:46:54 |
| khipu | ad97542 |
| cpu | Apple M5 |
| os | macOS-27.2-arm64-arm-64bit-Mach-O |
| python | Python 3.15.2 |
| node | v25.9.0 |
| c | Apple clang version 21.0.0 (clang-2100.3.34.2) |
| rust | rustc 1.100.0 (0ef1bc386 2026-11-09) |

### Start-up

An empty program, median of 21 runs: Khipu 3.2 ms · Python 12 ms · Node 20 ms · C 2.0 ms · Rust 2.1 ms.

### Sustained

Median of 5 runs, with the fastest and slowest run in brackets.

| Benchmark | Khipu | Python | Node | C | Rust | vs Python | vs Node |
|---|---|---|---|---|---|---|---|
| fib | 20 ms (18–23) | 147 ms (127–164) | 32 ms (30–39) | 5.9 ms (5–7) | 7.0 ms (6–14) | **7.4× faster** | **1.6× faster** |
| fib_iterative | 17 ms (15–32) | 416 ms (407–432) | 43 ms (38–50) | 9.0 ms (9–12) | 12 ms (10–16) | **24.9× faster** | **2.6× faster** |
| loop | 23 ms (22–41) | 2094 ms (1970–2123) | 136 ms (133–142) | 2.2 ms (2–5) | 2.5 ms (2–3) | **90.5× faster** | **5.9× faster** |
| nested_loops | 9.8 ms (8–11) | 238 ms (218–244) | 25 ms (25–32) | 4.1 ms (4–4) | 4.2 ms (4–4) | **24.1× faster** | **2.6× faster** |
| sieve | 18 ms (17–19) | 498 ms (482–524) | 49 ms (47–50) | 4.4 ms (4–5) | 4.9 ms (5–5) | **28.3× faster** | **2.8× faster** |
| matrix | 114 ms (112–140) | 239 ms (230–246) | 27 ms (26–30) | 3.0 ms (3–3) | 4.4 ms (4–5) | **2.1× faster** | 4.3× slower |
| mandelbrot | 5.9 ms (5–14) | 223 ms (211–235) | 24 ms (23–34) | 3.5 ms (3–8) | 3.7 ms (3–7) | **38.0× faster** | **4.1× faster** |
| lists | 14 ms (13–14) | 267 ms (264–270) | 68 ms (66–84) | 4.6 ms (4–5) | 5.2 ms (5–13) | **19.5× faster** | **4.9× faster** |
| list_index | 15 ms (14–28) | 78 ms (76–88) | 26 ms (24–38) | 2.9 ms (3–4) | 2.7 ms (2–8) | **5.3× faster** | **1.8× faster** |
| records | 7.0 ms (6–9) | 317 ms (313–350) | 26 ms (25–27) | 2.3 ms (2–3) | 2.1 ms (2–2) | **45.3× faster** | **3.7× faster** |
| strings | 198 ms (195–213) | 288 ms (271–327) | 40 ms (38–55) | 84 ms (82–85) | 105 ms (103–122) | **1.5× faster** | 4.9× slower |
| calls | 18 ms (16–19) | 188 ms (184–197) | 33 ms (32–63) | 2.1 ms (2–2) | 2.3 ms (2–3) | **10.5× faster** | **1.9× faster** |
| closures | 107 ms (106–110) | 230 ms (224–233) | 26 ms (25–45) | 4.7 ms (4–13) | 4.2 ms (4–4) | **2.1× faster** | 4.1× slower |
| locals | 11 ms (10–11) | 263 ms (263–294) | 61 ms (59–64) | 2.0 ms (2–3) | 2.4 ms (2–3) | **24.5× faster** | **5.7× faster** |
| globals | 9.2 ms (8–19) | 321 ms (313–338) | 26 ms (25–29) | 4.2 ms (4–6) | 10 ms (10–15) | **35.1× faster** | **2.9× faster** |
| record_access | 12 ms (10–12) | 842 ms (807–918) | 27 ms (26–39) | 5.1 ms (5–8) | 11 ms (11–14) | **72.7× faster** | **2.3× faster** |
| struct_access | 9.9 ms (10–15) | 183 ms (183–190) | 25 ms (24–28) | 4.6 ms (4–8) | 10 ms (10–11) | **18.5× faster** | **2.5× faster** |
| parallel | 224 ms (215–244) | 319 ms (313–331) | 62 ms (60–63) | 20 ms (19–20) | 20 ms (19–23) | **1.4× faster** | 3.6× slower |

### Cold start

Small inputs where start-up time matters. Median of 21 runs.

| Benchmark | Khipu | Python | Node | C | Rust | vs Python | vs Node |
|---|---|---|---|---|---|---|---|
| fib | 4.8 ms (4–6) | 22 ms (21–55) | 22 ms (21–35) | 2.4 ms (2–3) | 2.5 ms (2–3) | **4.6× faster** | **4.4× faster** |
| fib_iterative | 4.8 ms (5–7) | 51 ms (50–55) | 22 ms (21–40) | 2.7 ms (2–3) | 2.8 ms (3–6) | **10.8× faster** | **4.7× faster** |
| loop | 5.4 ms (5–7) | 219 ms (204–292) | 31 ms (29–42) | 2.0 ms (2–3) | 2.2 ms (2–3) | **40.5× faster** | **5.7× faster** |
| nested_loops | 3.9 ms (4–35) | 17 ms (16–61) | 22 ms (19–84) | 2.1 ms (2–6) | 2.3 ms (2–7) | **4.3× faster** | **5.5× faster** |
| sieve | 4.7 ms (4–13) | 26 ms (25–29) | 24 ms (23–56) | 2.3 ms (2–3) | 2.3 ms (2–3) | **5.6× faster** | **5.2× faster** |
| matrix | 6.0 ms (6–6) | 17 ms (16–38) | 21 ms (20–30) | 1.9 ms (2–4) | 2.2 ms (2–3) | **2.9× faster** | **3.6× faster** |
| mandelbrot | 3.8 ms (3–4) | 25 ms (24–28) | 22 ms (21–46) | 2.1 ms (2–5) | 2.3 ms (2–3) | **6.5× faster** | **5.7× faster** |
| lists | 4.8 ms (4–5) | 38 ms (37–61) | 26 ms (25–30) | 2.4 ms (2–6) | 2.8 ms (2–3) | **7.8× faster** | **5.4× faster** |
| list_index | 4.7 ms (4–11) | 18 ms (18–36) | 21 ms (20–24) | 2.0 ms (2–3) | 2.1 ms (2–3) | **3.8× faster** | **4.4× faster** |
| records | 4.2 ms (4–6) | 44 ms (42–48) | 23 ms (21–44) | 2.1 ms (2–3) | 2.3 ms (2–5) | **10.3× faster** | **5.4× faster** |
| strings | 23 ms (21–36) | 38 ms (38–41) | 24 ms (23–26) | 9.8 ms (10–11) | 10 ms (10–10) | **1.7× faster** | **1.0× faster** |
| calls | 5.4 ms (5–7) | 31 ms (29–33) | 23 ms (21–42) | 2.2 ms (2–5) | 2.3 ms (2–3) | **5.8× faster** | **4.3× faster** |
| closures | 14 ms (14–15) | 35 ms (33–63) | 22 ms (21–28) | 2.4 ms (2–3) | 2.5 ms (2–3) | **2.5× faster** | **1.6× faster** |
| locals | 4.5 ms (4–11) | 38 ms (37–41) | 26 ms (24–49) | 2.2 ms (2–3) | 2.3 ms (2–3) | **8.4× faster** | **5.7× faster** |
| globals | 4.9 ms (4–7) | 74 ms (72–95) | 22 ms (21–24) | 2.7 ms (2–3) | 3.9 ms (4–4) | **15.2× faster** | **4.6× faster** |
| record_access | 4.2 ms (4–4) | 92 ms (89–98) | 21 ms (20–43) | 2.2 ms (2–3) | 3.1 ms (3–4) | **21.9× faster** | **5.0× faster** |
| struct_access | 4.2 ms (4–4) | 29 ms (29–34) | 22 ms (21–40) | 2.2 ms (2–5) | 3.0 ms (3–3) | **7.0× faster** | **5.2× faster** |
| parallel | 9.4 ms (9–22) | 106 ms (104–111) | 40 ms (38–50) | 2.5 ms (2–3) | 2.9 ms (2–3) | **11.3× faster** | **4.3× faster** |

### Peak memory

Highest resident memory of any sustained run (cold run for start-up).

| Benchmark | Khipu | Python | Node | C | Rust |
|---|---|---|---|---|---|
| fib | 6.2 MiB | 12.9 MiB | 52.0 MiB | 1.6 MiB | 1.8 MiB |
| fib_iterative | 6.6 MiB | 12.9 MiB | 53.2 MiB | 1.6 MiB | 1.8 MiB |
| loop | 6.1 MiB | 12.8 MiB | 54.4 MiB | 1.6 MiB | 1.8 MiB |
| nested_loops | 6.4 MiB | 12.9 MiB | 52.2 MiB | 1.6 MiB | 1.8 MiB |
| sieve | 11.5 MiB | 35.8 MiB | 80.0 MiB | 4.5 MiB | 4.7 MiB |
| matrix | 9.3 MiB | 13.5 MiB | 55.2 MiB | 1.9 MiB | 2.2 MiB |
| mandelbrot | 6.5 MiB | 12.9 MiB | 54.0 MiB | 1.6 MiB | 1.8 MiB |
| lists | 31.2 MiB | 129.8 MiB | 226.3 MiB | 26.6 MiB | 26.8 MiB |
| list_index | 6.4 MiB | 12.8 MiB | 52.5 MiB | 1.6 MiB | 1.8 MiB |
| records | 6.5 MiB | 12.9 MiB | 54.9 MiB | 1.6 MiB | 1.8 MiB |
| strings | 4.7 MiB | 12.9 MiB | 60.8 MiB | 1.6 MiB | 1.9 MiB |
| calls | 6.4 MiB | 12.8 MiB | 54.0 MiB | 1.6 MiB | 1.8 MiB |
| closures | 4.6 MiB | 12.9 MiB | 52.4 MiB | 1.6 MiB | 1.8 MiB |
| locals | 6.3 MiB | 12.7 MiB | 54.0 MiB | 1.6 MiB | 1.8 MiB |
| globals | 6.3 MiB | 12.9 MiB | 52.4 MiB | 1.6 MiB | 1.8 MiB |
| record_access | 6.2 MiB | 12.9 MiB | 52.4 MiB | 1.6 MiB | 1.8 MiB |
| struct_access | 6.2 MiB | 12.8 MiB | 52.5 MiB | 1.6 MiB | 1.8 MiB |
| parallel | 16.3 MiB | 22.4 MiB | 129.1 MiB | 1.8 MiB | 1.9 MiB |
| empty | 4.6 MiB | 12.8 MiB | 48.3 MiB | 1.6 MiB | 1.8 MiB |

Raw samples for every run are in [`benchmarks/results/latest.json`](../benchmarks/results/latest.json).
## HTTP

Khipu, Node (built-in `http`), Go (`net/http`) and Rust (`std` only, one thread per connection),
same three routes (`/hello`, `/json`, `/file`), same box, same `wrk` command:
`wrk -t4 -c100 -d30s URL/ROUTE`. Requests/sec. Khipu, Node and Go keep connections alive; Rust-std closes each one.
Generated by `scripts/bench-http.sh`, not edited by hand.

| server | /hello | /json | /file |
|---|---|---|---|
| khipu | 142713.32 | 137716.43 | 94406.98 |
| node | 121101.03 | 115441.24 | 120659.27 |
| go | 131427.12 | 129797.50 | 131653.54 |
| rust-std | 31415.06 | 28610.75 | 31021.24 |
