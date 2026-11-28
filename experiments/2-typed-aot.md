# Experiment 2 — whole-program typed AOT, first pass

## Context

Third step of "Experimental phase 1: Near C on typed code" in ROADMAP.md, and the first on its widest item: extend the kernel IR from numbers, bools, flat structs and number lists to records, lists, strings and closures, so that every function whose types are known compiles, with bytecode only for what stays dynamic.

The item is far larger than one experiment, so it was taken in slices, smallest and most likely to pay first, each a commit through the pre-commit hook and each measured with the full suite. A slice was kept only if it made at least one benchmark faster by more than the run-to-run spread, made none slower beyond it, and kept start-up for an empty program under 5 ms. The suggested order (lists, strings, calls and closures, records, then compiling on proof instead of heat) was changed where the code said otherwise; the reasons are under each slice.

## Machine and command

| | |
|---|---|
| date | 2026-11-28 |
| branch | `typed-aot` from `main` (7a816e2) |
| cpu | Apple M5 |
| os | macOS-27.2-arm64-arm-64bit-Mach-O |
| python | Python 3.15.2 |
| node | v25.9.0 |
| c | Apple clang version 21.0.0 (clang-2100.3.34.2) |
| rust | rustc 1.100.0 (0ef1bc386 2026-11-09) |
| command | `python3 scripts/bench.py --no-write` |

A 24-hour HTTP soak (`wrk -t4 -c100 -d24h` against `benchmarks/http/server.kp`) was started on the same machine shortly after the Before run and ran through every later run, with load averages around 13. It mostly shows in `parallel`, which needs all cores: 272 ms Before, 419 ms After, and 436 ms for the unchanged base binary measured under the same load. To keep the comparisons honest, the After numbers below are backed by an interleaved run of the base binary and the branch binary on the same programs at the suite's sustained sizes, seven alternating runs each, median shown.

## Before

`python3 scripts/bench.py --no-write` on 7a816e2, before any change. Full output:

```
fib             cold      Khipu 5.3 ms  Python 24 ms  Node 23 ms  C 2.5 ms  Rust 2.8 ms
fib             sustained Khipu 21 ms  Python 142 ms  Node 35 ms  C 5.9 ms  Rust 6.0 ms
fib_iterative   cold      Khipu 12 ms  Python 59 ms  Node 26 ms  C 3.1 ms  Rust 3.4 ms
fib_iterative   sustained Khipu 86 ms  Python 490 ms  Node 49 ms  C 11 ms  Rust 12 ms
loop            cold      Khipu 6.4 ms  Python 251 ms  Node 37 ms  C 2.4 ms  Rust 2.6 ms
loop            sustained Khipu 28 ms  Python 2309 ms  Node 161 ms  C 2.5 ms  Rust 2.8 ms
nested_loops    cold      Khipu 4.4 ms  Python 19 ms  Node 24 ms  C 2.2 ms  Rust 2.6 ms
nested_loops    sustained Khipu 9.6 ms  Python 247 ms  Node 26 ms  C 4.2 ms  Rust 4.3 ms
sieve           cold      Khipu 9.4 ms  Python 27 ms  Node 24 ms  C 2.1 ms  Rust 2.3 ms
sieve           sustained Khipu 190 ms  Python 541 ms  Node 53 ms  C 5.1 ms  Rust 5.3 ms
matrix          cold      Khipu 6.1 ms  Python 18 ms  Node 23 ms  C 2.2 ms  Rust 2.4 ms
matrix          sustained Khipu 125 ms  Python 279 ms  Node 32 ms  C 3.3 ms  Rust 5.0 ms
mandelbrot      cold      Khipu 4.1 ms  Python 26 ms  Node 23 ms  C 2.2 ms  Rust 2.5 ms
mandelbrot      sustained Khipu 6.6 ms  Python 266 ms  Node 28 ms  C 4.1 ms  Rust 4.3 ms
lists           cold      Khipu 12 ms  Python 42 ms  Node 28 ms  C 2.6 ms  Rust 3.1 ms
lists           sustained Khipu 98 ms  Python 305 ms  Node 77 ms  C 5.0 ms  Rust 5.8 ms
list_index      cold      Khipu 5.0 ms  Python 20 ms  Node 23 ms  C 2.1 ms  Rust 2.2 ms
list_index      sustained Khipu 15 ms  Python 85 ms  Node 26 ms  C 3.0 ms  Rust 2.7 ms
records         cold      Khipu 21 ms  Python 47 ms  Node 24 ms  C 2.1 ms  Rust 2.4 ms
records         sustained Khipu 175 ms  Python 353 ms  Node 27 ms  C 2.4 ms  Rust 2.3 ms
strings         cold      Khipu 24 ms  Python 41 ms  Node 25 ms  C 10 ms  Rust 11 ms
strings         sustained Khipu 211 ms  Python 305 ms  Node 43 ms  C 90 ms  Rust 112 ms
calls           cold      Khipu 12 ms  Python 33 ms  Node 24 ms  C 2.3 ms  Rust 2.3 ms
calls           sustained Khipu 90 ms  Python 218 ms  Node 39 ms  C 2.3 ms  Rust 3.2 ms
closures        cold      Khipu 16 ms  Python 38 ms  Node 25 ms  C 2.6 ms  Rust 2.6 ms
closures        sustained Khipu 124 ms  Python 253 ms  Node 30 ms  C 5.0 ms  Rust 4.6 ms
locals          cold      Khipu 4.9 ms  Python 42 ms  Node 28 ms  C 2.3 ms  Rust 2.6 ms
locals          sustained Khipu 12 ms  Python 309 ms  Node 70 ms  C 2.2 ms  Rust 2.8 ms
globals         cold      Khipu 24 ms  Python 82 ms  Node 24 ms  C 2.9 ms  Rust 4.2 ms
globals         sustained Khipu 107 ms  Python 357 ms  Node 30 ms  C 5.3 ms  Rust 12 ms
record_access   cold      Khipu 29 ms  Python 105 ms  Node 25 ms  C 2.7 ms  Rust 3.6 ms
record_access   sustained Khipu 254 ms  Python 956 ms  Node 28 ms  C 5.1 ms  Rust 12 ms
struct_access   cold      Khipu 4.6 ms  Python 34 ms  Node 25 ms  C 2.4 ms  Rust 3.4 ms
struct_access   sustained Khipu 11 ms  Python 210 ms  Node 29 ms  C 4.9 ms  Rust 12 ms
parallel        cold      Khipu 12 ms  Python 126 ms  Node 48 ms  C 3.0 ms  Rust 3.3 ms
parallel        sustained Khipu 272 ms  Python 433 ms  Node 74 ms  C 22 ms  Rust 22 ms
empty           cold      Khipu 3.4 ms  Python 13 ms  Node 22 ms  C 2.1 ms  Rust 2.3 ms
```

## Slices

| # | Slice | Kept | Benchmarks it moved (sustained, full suite) |
|---|---|---|---|
| 0 | Top-level functions of the main script stay globals | yes | `calls` 90 → 20 ms, `fib_iterative` 86 → 15 ms |
| 1 | Lists of bools, `push`, `for x in list`, lists around loops | yes | `sieve` 194 → 21 ms, `lists` 90 → 15 ms |
| 2 | Number and bool globals, functions that return nothing | yes | `globals` 90 → 11 ms |
| 3 | Records: read-only around loops, literals, returned | yes | `records` 176 → 7.2 ms, `record_access` 261 → 12 ms |
| — | Struct sharing fix (correctness, not speed) | yes | none, by design |
| 4 | Strings as opaque handles | not built | measured first; see below |
| 5 | Compile typed functions on their first call | reverted | none faster; 200 typed functions called once 3.9 → 15.5 ms |

### 0. Functions at the top of the main script stay globals

Not on the suggested list, found while asking why `calls` was interpreted at all: its top-level loop calls `identity`, and the compiler had made `identity` a local of the main script because no other function refers to it. A loop is only compiled when every function it calls is a global, so the loop stayed on the bytecode. Functions declared at the top level now always go in a global slot; a call from the main script goes through `CallGlobal` instead of a local, which costs nothing measurable (`locals` and `fib` unchanged), and redefining the function still invalidates compiled code through the existing `SetGlobal` path. One line in `src/compiler.rs`, with a test that a loop sees the new definition after `step = fn ...`. This was the cheapest slice and is first because everything later builds on top-level loops reaching their callees.

### 1. Lists, finished

A list in a kernel is now three values: a handle (the address of the `Vec<f64>` or `Vec<bool>` inside the `List`, which the boundary holds borrowed mutably for the whole call), a data pointer and a length. Bools are stored as bytes, the layout `List::Bools` already has. `push` calls one of two small `extern "C"` helpers that grow the vector and return the new data pointer; the kernel keeps the length. `for x in xs` is a counter loop that reads the length every round, as `ForNext` does, so pushing while iterating behaves the same. Loop kernels now take their variables like function parameters, so a loop around a list compiles: number and bool variables are written back, lists are used in place. An empty list made with `[]` has the number representation; when a loop's kernel only lowers with it as a list of bools (the first loop of `sieve` pushes `true`), it is retried that way and the boundary switches the empty list to `List::Bools` before running.

Kept rules and their tests: `push` and index stores set the context's write flag, so a kernel that pushed and then failed raises the error itself instead of being rerun (`a_kernel_that_fails_after_a_push_raises_without_pushing_twice`). Doing that test found a gap that predates this branch: a native loop that had written and then failed dropped the current values of its loop variables, so a program that caught the error saw stale numbers. The loop variables are now written back before the error is raised. A redefined `push` invalidates like `len` and `range` (the three checks are one `Builtins` value now).

Rejected, and why: `push` onto a list that came in as a parameter of a function called from another kernel, because the caller's cached data pointer and length would go stale (only the root function's parameters and a loop's variables may be pushed onto); a recursive call that passes a list the root may push onto, for the same reason; copying or reassigning a list variable, which would make two caches of one list; lists made inside a kernel and lists of lists, which need a list value the kernel can build and hand back, the next step for `matrix`. The WebAssembly backend refuses every list kernel, with a test.

### 2. Number and bool globals

The suggested third slice was calls and closures; calls to known functions were already direct, and what kept `globals` interpreted was that `bump()` writes a global and returns nothing. Every number or bool global a group touches gets a slot in a buffer of up to 16; the boundary fills it from the globals before the call, checks each still holds the kind it was compiled for (otherwise the call runs on the bytecode), and writes it back afterwards, on success and when a kernel that has written fails. Writes to globals do not need the write flag: they are buffered, so a kernel that fails without having written to a list leaves the globals untouched and is rerun. A loop variable that a called function also uses as a global is refused, so one variable never has two copies. A function with no `return value` returns `none` from native code and can only be called as a statement. Tests cover reads and writes across calls, `none`, the loop-variable conflict, and a global incremented exactly once by a call that writes a list and then fails.

### 3. Records

`Type::Record` carries no fields, so a record can only enter a kernel checked at run time. Three cases turned out clean, and they are the ones built:

- A record that is a loop variable is unpacked like a struct: its number and bool fields at the moment the loop is first compiled give a layout, and on every entry the boundary reads those fields by name, refusing the native call if one is missing or holds another kind. The record is read only; a loop that writes a field stays interpreted.
- A record literal inside a kernel is a flat layout, like a struct literal, also read only.
- An unannotated function whose every `return` is a record literal with the same field names returns that layout (fields guessed from the literal: bool for comparisons and `!`, number otherwise, and the lowering refuses the function if the guess is wrong). At the boundary the fields become a `Record` again.

That was enough for `records` and `record_access`, now 24 and 21 times faster and both ahead of Node. Records passed to functions as `record` parameters, records stored in lists, and records with string fields stay on the bytecode. The per-site field cache of the interpreter was not needed: a check at entry is cheaper than a check per read, and nothing can change a record while a kernel runs, since a kernel never calls back into the interpreter.

### A correctness fix found on the way

Writing the record rules made it clear that structs had a hole from Experiment 1: a struct is shared by reference in the interpreter, but a kernel copied its fields, so `let q = p` followed by `q.x = 5` changed `p.x` only on the bytecode, and a kernel writing a field of a struct parameter never wrote it back. A kernel now writes and returns only a struct it created (a literal, or a call result, which inside a group is always a fresh literal) and never copies a struct variable. No benchmark changed; `native_code_shares_a_struct_the_way_the_interpreter_does` gave 200 instead of 1000 before the fix.

### 4. Strings: measured, not built

Before writing any string code the `strings` benchmark was profiled with `sample` at ten times its sustained size. On the main thread about 60% of the samples are in `malloc`, `free`, `realloc`, `memmove`, the UTF-8 check and number formatting, and a further 10% is a clock read inside the allocator's `free`; the bytecode loop itself is about 13%. Native code would still allocate and copy every string, so the most it could remove is the dispatch, a fifth of the time at best, while adding reference counting on every path out of a kernel, faults included, and new `unsafe` for the helpers. That is the case the item allows to be a result: strings do not pay as kernel values here. What would pay is fewer allocations, joining a template and the `+` after it into one string, which is an interpreter change and not part of this item.

### 5. From hot-count to proven types: measured and reverted

Typed functions compiled on their first call instead of the 64th (0239960). No benchmark got faster: every hot path in the suite is a loop, and loops already compile on first reach. The cost was measured on 200 small typed functions each called once: 3.9 ms interpreted, 15.5 ms with the change, about 58 microseconds of Cranelift per function. Compiling everything at load would cost the same for every function whether called or not. The count stays for functions without loops, and the change was reverted (b50cd3d). `MAX_COMPILES` and the rule that compiled code is never freed are unchanged.

## After

`python3 scripts/bench.py --no-write` on 57fb356, the head of the branch, under the soak's load. Full output:

```
fib             cold      Khipu 5.6 ms  Python 26 ms  Node 24 ms  C 2.8 ms  Rust 2.8 ms
fib             sustained Khipu 22 ms  Python 148 ms  Node 35 ms  C 5.9 ms  Rust 6.1 ms
fib_iterative   cold      Khipu 6.3 ms  Python 60 ms  Node 26 ms  C 3.2 ms  Rust 3.5 ms
fib_iterative   sustained Khipu 18 ms  Python 537 ms  Node 45 ms  C 9.6 ms  Rust 12 ms
loop            cold      Khipu 6.4 ms  Python 252 ms  Node 36 ms  C 2.4 ms  Rust 2.7 ms
loop            sustained Khipu 25 ms  Python 2399 ms  Node 151 ms  C 2.6 ms  Rust 2.7 ms
nested_loops    cold      Khipu 4.5 ms  Python 19 ms  Node 22 ms  C 2.4 ms  Rust 2.7 ms
nested_loops    sustained Khipu 9.9 ms  Python 268 ms  Node 27 ms  C 4.4 ms  Rust 4.4 ms
sieve           cold      Khipu 5.1 ms  Python 28 ms  Node 26 ms  C 2.4 ms  Rust 2.5 ms
sieve           sustained Khipu 19 ms  Python 501 ms  Node 54 ms  C 5.0 ms  Rust 5.4 ms
matrix          cold      Khipu 6.5 ms  Python 19 ms  Node 23 ms  C 2.2 ms  Rust 2.6 ms
matrix          sustained Khipu 123 ms  Python 289 ms  Node 29 ms  C 3.2 ms  Rust 4.8 ms
mandelbrot      cold      Khipu 4.4 ms  Python 28 ms  Node 23 ms  C 2.4 ms  Rust 2.7 ms
mandelbrot      sustained Khipu 6.6 ms  Python 288 ms  Node 25 ms  C 3.8 ms  Rust 4.0 ms
lists           cold      Khipu 5.6 ms  Python 44 ms  Node 28 ms  C 2.6 ms  Rust 3.0 ms
lists           sustained Khipu 15 ms  Python 317 ms  Node 69 ms  C 4.8 ms  Rust 5.8 ms
list_index      cold      Khipu 5.1 ms  Python 22 ms  Node 23 ms  C 2.4 ms  Rust 2.6 ms
list_index      sustained Khipu 15 ms  Python 84 ms  Node 26 ms  C 3.1 ms  Rust 2.8 ms
records         cold      Khipu 4.6 ms  Python 48 ms  Node 25 ms  C 2.3 ms  Rust 2.6 ms
records         sustained Khipu 7.3 ms  Python 385 ms  Node 28 ms  C 2.4 ms  Rust 2.4 ms
strings         cold      Khipu 25 ms  Python 43 ms  Node 27 ms  C 11 ms  Rust 11 ms
strings         sustained Khipu 245 ms  Python 305 ms  Node 45 ms  C 89 ms  Rust 121 ms
calls           cold      Khipu 5.7 ms  Python 34 ms  Node 25 ms  C 2.4 ms  Rust 2.5 ms
calls           sustained Khipu 20 ms  Python 214 ms  Node 39 ms  C 2.5 ms  Rust 2.4 ms
closures        cold      Khipu 15 ms  Python 38 ms  Node 24 ms  C 2.6 ms  Rust 2.7 ms
closures        sustained Khipu 119 ms  Python 274 ms  Node 29 ms  C 4.9 ms  Rust 4.4 ms
locals          cold      Khipu 4.8 ms  Python 42 ms  Node 27 ms  C 2.4 ms  Rust 2.5 ms
locals          sustained Khipu 12 ms  Python 299 ms  Node 68 ms  C 2.6 ms  Rust 2.8 ms
globals         cold      Khipu 5.7 ms  Python 85 ms  Node 25 ms  C 3.0 ms  Rust 4.3 ms
globals         sustained Khipu 11 ms  Python 366 ms  Node 29 ms  C 4.8 ms  Rust 11 ms
record_access   cold      Khipu 4.9 ms  Python 105 ms  Node 23 ms  C 2.7 ms  Rust 3.4 ms
record_access   sustained Khipu 12 ms  Python 957 ms  Node 27 ms  C 5.1 ms  Rust 11 ms
struct_access   cold      Khipu 4.7 ms  Python 35 ms  Node 24 ms  C 2.7 ms  Rust 3.4 ms
struct_access   sustained Khipu 11 ms  Python 222 ms  Node 28 ms  C 4.9 ms  Rust 12 ms
parallel        cold      Khipu 12 ms  Python 148 ms  Node 50 ms  C 3.3 ms  Rust 3.7 ms
parallel        sustained Khipu 419 ms  Python 630 ms  Node 69 ms  C 21 ms  Rust 22 ms
empty           cold      Khipu 3.6 ms  Python 13 ms  Node 22 ms  C 2.3 ms  Rust 2.6 ms
```

Base binary (7a816e2) against the branch, interleaved, same load, sustained sizes, median of seven:

```
calls          base    86.1 ms  head    19.9 ms    4.3x
fib_iterative  base    85.4 ms  head    17.9 ms    4.8x
lists          base    85.1 ms  head    15.4 ms    5.5x
sieve          base   215.6 ms  head    19.6 ms   11.0x
globals        base   101.4 ms  head     9.6 ms   10.5x
records        base   175.7 ms  head     7.8 ms   22.5x
record_access  base   253.2 ms  head    11.7 ms   21.6x
list_index     base    14.1 ms  head    13.9 ms    1.0x
struct_access  base    10.5 ms  head    10.1 ms    1.0x
fib            base    20.3 ms  head    20.4 ms    1.0x
loop           base    25.7 ms  head    24.9 ms    1.0x
locals         base    10.9 ms  head    10.7 ms    1.0x
strings        base   212.4 ms  head   218.4 ms    (median of ten, spread 204 to 421 ms)
closures       base   124.6 ms  head   117.8 ms
matrix         base   123.8 ms  head   124.0 ms
parallel       base   435.6 ms  head   436.3 ms
```

Against Node, sustained: faster on 14 of 18 (was 7), the four left being `matrix`, `strings`, `closures` and `parallel`. Start-up for an empty program 3.6 ms against 3.4 ms Before, inside the spread and under the 5 ms target.

## What was kept

Slices 0 to 3 and the struct fix, with these tests: `jit::tests::lists_of_bools_pushes_and_walks_match_the_interpreter` and `list_kernels_reject_what_they_cannot_keep_in_step`; in `interpreter::tests`, `a_top_level_loop_calls_the_current_definition_of_a_function`, `a_kernel_that_fails_after_a_push_raises_without_pushing_twice`, `native_loops_grow_and_walk_lists_like_the_interpreter`, `native_code_reads_and_writes_number_and_bool_globals`, `records_in_native_code_keep_their_fields_and_their_errors` and `native_code_shares_a_struct_the_way_the_interpreter_does`; `tests/wasm_kernels.rs` checks that list, global and `none` kernels are refused by the WebAssembly backend; and `tests/native_memory.rs` crosses into native code half a million times with records returned, lists passed and pushed onto, and loops entered over lists, and checks resident memory stays within 8 MB (it reads 211 MB against 30 MB when one reference per returned record is leaked on purpose). One new `unsafe` block, in `jit.rs`, growing a borrowed vector through its handle; CONTRIBUTING.md now counts five.

Review of the branch found two holes, both closed with a test before the merge: a compiled function called from another module read and wrote the caller's globals by its own slot numbers (`native_code_uses_the_globals_of_the_module_that_defined_the_function`), and a function in the group could call back to the root with a list the root then grew, leaving the caller's data pointer stale (`pushes` in `list_kernels_reject_what_they_cannot_keep_in_step`).

## What was rejected, and why

- Strings as kernel values: allocation-bound, measured above.
- Compiling on proof instead of heat: no gain, a measured cost, reverted.
- Closures: the `closures` benchmark's counter escapes the function that made it and writes a captured cell, which the item's own rule keeps dynamic. A closure called where it is made could be lifted into a group function taking its captures as arguments, but no benchmark has one, so by the keep rule it would not have been kept.
- Writing a field of a record, and records in lists or as parameters: a record has no static shape, and the read-only entry check is what makes the unpacking safe without a guard per access.

## What is left

- Closures that escape: the benchmark case needs the loop to call a closure held in a local, guarded by identity on every entry, with its captured cells buffered at the boundary like globals. The buffer and the identity check are the same machinery as slice 2; the work is in naming captured variables per closure rather than per name.
- Lists made inside a kernel and lists of lists, for `matrix`: a kernel needs to build a list value and hand it back, and to borrow inner lists for the length of a call.
- Strings, if allocation is first made cheaper in the interpreter.
- Records as `record` parameters, which would need the checker to carry field types.

The roadmap box stays open with a note saying how far this got.
