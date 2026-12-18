A record of my solutions for 2026 [Advent Of Code](https://adventofcode.com/2026 "AoC").

Notice, that since last year the event consists of only 12 days.

To run the solution, run the whole project `cargo run x y` setting `x` as day and `y` task number. Most solutions include `#[test]` functions, with AoC examples and additional tests. Those can be all run through `cargo test`. There is third optional `suffix` parameter that will be appended to the input data file name. One can use it instead of `cargo test` functionality for manual testing.

Data for each task can be accessed through the site. It should be placed in the data folder with name `dayx.txt`, where `x` is the day number. Additional test data should have the same name, but with an additional suffix, for example `dayxtest.txt`.

During the build, data and source files are going to be created by the `build.rs` script if missing. If `cargo` errors about missing solution file dependency you need to rebuild manually — that is, either create the file by hand, change any of the unignored source files, or run `cargo clean -p` — and then build again.

Also, if there is no pre-commit scrip, a default one is created — it runs `cargo test` and checks if the star count in this files matches.

Run can be timed using `--time` or `-t` flag. Do not forget to use optimized release profile. For example `cargo run --release 1 2 -t`.

All solutions but day 11 part 2 run in under a second. For day 6 and 10 I did get some semi-obvious hints on how to improve these solutions. To improve day 11 I would need to rewrite my solution to something idiomatic, which would not be mine solution at all, thus I left it as is with some minor optimizations — and it runs on my machine in under 9 seconds.

<!--Performance notes-->
<!--STAR_COUNT_START-->
24/24⭐
<!--STAR_COUNT_END-->
<!--CALENDAR_START-->
|            | 火 | 水 | 木 | 金 | 土 | 日 | 月 |
|:-----------|-------|-------|-------|-------|-------|-------|-------|
| **Week 1** |⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;⭐|
| **Week 2** |⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;⭐|⭐&nbsp;🌟|||
<!--CALENDAR_END-->

<!--Copy paste calendar templates ⭐&nbsp;⭐ ⭐&nbsp;🌟-->

A rundown of the time invested in each day puzzle (includes coding and coding-adjacent activities). Bar sections represent from the leftmost: first part solution, second part solution, solutions refinement and utilities.

```
Day  0 | ||██████████████████████ 281
Day  1 | ████|| 53
Day  2 | ██████|█| 90
Day  3 | ███|██|█ 73
Day  4 | ███||██ 65
Day  5 | ███████|█| 105
Day  6 | ███████████|███████|██████████████ 398
Day  7 | ███|██████████████████████████████████| 469
Day  8 | ██|████████| 122
Day  9 | ██████████|██████████████████████████████████████████████|█████████ 815
Day 10 | █████|████|███████ 198
Day 11 | ███|████████████████|████ 286
Day 12 | █████████|| 116
```
A total of 51 hours.