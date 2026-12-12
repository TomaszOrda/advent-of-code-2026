use std::time::{Duration, Instant};

pub mod utils;

mod day1part1; mod day1part2;
mod day2part1; mod day2part2;
mod day3part1; mod day3part2;
mod day4part1; mod day4part2;
mod day5part1; mod day5part2;
mod day6part1; mod day6part2;
mod day7part1; mod day7part2;
mod day8part1; mod day8part2;
mod day9part1; mod day9part2;
mod day10part1; mod day10part2;
mod day11part1; mod day11part2;
mod day12part1;
fn main() {
    type SolutionPointer = fn(&str) -> String;
    let solutions: [[SolutionPointer; 2]; 12] = [
        [day1part1::solution, day1part2::solution], 
        [day2part1::solution, day2part2::solution], 
        [day3part1::solution, day3part2::solution], 
        [day4part1::solution, day4part2::solution], 
        [day5part1::solution, day5part2::solution], 
        [day6part1::solution, day6part2::solution], 
        [day7part1::solution, day7part2::solution], 
        [day8part1::solution, day8part2::solution], 
        [day9part1::solution, day9part2::solution], 
        [day10part1::solution, day10part2::solution], 
        [day11part1::solution, day11part2::solution], 
        [day12part1::solution, |x|x.to_string()]
    ];

    let positional_args = &mut std::env::args().skip(1).filter(|arg| !arg.starts_with("-"));
    let day: usize = positional_args
        .next()
        .expect("No day provided")
        .parse()
        .expect("Invalid day");
    let part: usize = positional_args
        .next()
        .expect("No part provided")
        .parse()
        .expect("Invalid part");
    let optional_arguments = &mut std::env::args().skip(1).filter(|arg| arg.starts_with("-")).collect::<Vec<String>>();

    assert!((part != 2 || day != 12) && (1..=2).contains(&part) && (1..=12).contains(&day),
            "Wrong day/part!");
    let suffix: String = positional_args.next().unwrap_or_default();
    
    let input_file: String = format!("data/day{day}{suffix}.txt");
    let input: String = std::fs::read_to_string(input_file).unwrap();

    let timing_mode: bool = optional_arguments.contains(&format!("--time")) || optional_arguments.contains(&format!("-t"));


    let solution_start = Instant::now();
    println!("{}", solutions[day - 1][part - 1](&input));
    let solution_time = Instant::now().duration_since(solution_start);
    if timing_mode{
        println!("Finished in {}", format_duration(solution_time));
    }


}

fn format_duration(duration:Duration)->String{
    if duration<Duration::from_millis(1){
        return format!("{:.3}µs",duration.as_secs_f32()*1_000_000.0);
    }
    if duration<Duration::from_secs(1){
        return format!("{:.3}ms",duration.as_secs_f32()*1_000.0);
    }
    return format!("{:.3}s",duration.as_secs_f32());
}