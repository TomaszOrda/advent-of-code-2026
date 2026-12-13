A record of my solutions for 2026 [Advent Of Code](https://adventofcode.com/2026 "AoC").

Notice, that since 2025 the event consists of only 12 days.

Solutions for each day and task are in separate files. Sumbmited (unoptimized) solutions are placed in `\src\Old\`.

To run the solution, run the whole project `cargo run x y` setting `x` as day and `y` task number. Most solutions include `#[test]` functions, with AoC examples and additional tests. Those can be all run through `cargo test`. There is third optional `suffix` parameter that will be appended to the input data file name. One can use it instead of `cargo test` functionality for manual testing.

Data for each task can be accessed through the site. It should be placed in the data folder with name `dayx.txt`, where `x` is the day number. Additional test data should have the same name, but with an additional suffix, for example `dayxtest.txt`.

During the build, data and source files are going to be created by the `build.rs` script if missing. If `cargo` errors about missing solution file dependency you need to rebuild manually — that is, either create the file by hand, change any of the unignored source files, or run `cargo clean -p` — and then build again.

Also, if there is no pre-commit scrip, a default one is created — it runs `cargo test` and checks if the star count in this files matches.

Run can be timed using `--time` or `-t` flag. Do not forget to use optimized release profile. For example `cargo run --release 1 2 -t`.

<!--Performance notes-->

<!--STAR_COUNT_START-->
0/24⭐
<!--STAR_COUNT_END-->
<!--CALENDAR_START-->
|            | 火 | 水 | 木 | 金 | 土 | 日 | 月 |
|:-----------|-------|-------|-------|-------|-------|-------|-------|
| **Week 1** ||||||||
| **Week 2** ||||||||
<!--CALENDAR_END-->

<!--Copy paste calendar templates ⭐&nbsp;⭐ ⭐&nbsp;🌟-->

<!--Estimated time-->