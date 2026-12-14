A record of my solutions for 2026 [Advent Of Code](https://adventofcode.com/2026 "AoC").

Notice, that since last year the event consists of only 12 days.

To run the solution, run the whole project `cargo run x y` setting `x` as day and `y` task number. Most solutions include `#[test]` functions, with AoC examples and additional tests. Those can be all run through `cargo test`. There is third optional `suffix` parameter that will be appended to the input data file name. One can use it instead of `cargo test` functionality for manual testing.

Data for each task can be accessed through the site. It should be placed in the data folder with name `dayx.txt`, where `x` is the day number. Additional test data should have the same name, but with an additional suffix, for example `dayxtest.txt`.

During the build, data and source files are going to be created by the `build.rs` script if missing. If `cargo` errors about missing solution file dependency you need to rebuild manually — that is, either create the file by hand, change any of the unignored source files, or run `cargo clean -p` — and then build again.

Also, if there is no pre-commit scrip, a default one is created — it runs `cargo test` and checks if the star count in this files matches.

Run can be timed using `--time` or `-t` flag. Do not forget to use optimized release profile. For example `cargo run --release 1 2 -t`.

Solutions that do not run under a second are the part 2 for days 9, 10 and 11 — those take about 10 seconds each.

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
Prep   | ||██████████████████████ 275

Day 1  | ████|█|█ 53
Day 2  | ██████|█|█ 90
Day 3  | ███|██|█ 73
Day 4  | ███|█|██ 65
Day 5  | ███████|█ 105
Day 6  | ███████████|███████|█████████████ 398
Day 7  | ███|█████████████████████████████████ 469
Day 8  | ██|███████|█ 122
Day 9  | ██████████|█████████████████████████████████████████████|█████ 767
Day 10 | █████|████|███ 147
Day 11 | ███|███████████████|█ 236
Day 12 | █████████|█ 116
```
A total of 48.5 hours.