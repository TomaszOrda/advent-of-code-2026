use crate::utils::Grid;

const TREE: char = '#';
const PLOT: char = '.';

fn is_grid_aligned_square(top_left:&(i32, i32), top_right:&(i32, i32), grid: &Grid<char>) -> bool{
    if top_left == top_right {return false}
    let width: i32 = top_right.0 - top_left.0;
    if width == 0 {return false}
    let bottom_line_coordinate: i32 = top_left.1+width;
    let bottom_left: &(i32, i32) = &(top_left.0, bottom_line_coordinate);
    let bottom_right: &(i32, i32) = &(top_right.0, bottom_line_coordinate);
    [top_left, top_right, bottom_left, bottom_right].iter().all(|pos| grid.get(pos.0, pos.1).unwrap_or(&PLOT) == &TREE)
}

fn number_of_grid_aligned_squares(top_left:&(i32, i32), grid: &Grid<char>) -> u32{
    (top_left.0..grid.width).map(|x: i32| 
                                 (x, top_left.1))
                              .filter(|top_right: &(i32, i32)| 
                                      is_grid_aligned_square(top_left, top_right, grid))
                              .count() as u32
}

pub fn solution(input: &str) -> String { 
    let grid = Grid::new(input.lines().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>());
    let grid_aligned_squares: u32 = grid.iter_flat()
                                        .filter(|&(x,y)| 
                                                grid.get(x,y).unwrap() == &TREE)
                                        .map(|pos: (i32, i32)| 
                                             number_of_grid_aligned_squares(&pos, &grid))
                                        .sum::<u32>();
    format!("{grid_aligned_squares}") 
} 
 
#[test] 
fn basic_test1() { 
    let input:String = 
"#...#
.....
.....
.....
#...#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test2() { 
    let input:String = 
".#..#
.....
.....
.#..#
....."
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test3() { 
    let input:String = 
".....
.....
.##..
.##..
....."
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test4() { 
    let input:String = 
"#.###
.##.#
##.##
.#.#.
.##.#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test5() { 
    let input:String = 
"#..#
.##.
.##.
#..#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2".to_string()) 
} 
#[test] 
fn basic_test6() { 
    let input:String = 
"#...#
.....
..#.#
.....
#.#.#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2".to_string()) 
} 
#[test] 
fn basic_test7() { 
    let input:String = 
"#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2".to_string()) 
} 
#[test] 
fn basic_test8() { 
    let input:String = 
".##..
.##.#
.....
#.##.
..##."
.chars().collect::<String>();
    assert_eq!(solution(&input), "2".to_string()) 
} 
#[test] 
fn basic_test9() { 
    let input:String = 
"#.#.#
.....
#.#.#
.....
#.#.#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "5".to_string()) 
} 
#[test] 
fn basic_test10() { 
    let input:String = 
"#####
#####
#####
#####
#####"
.chars().collect::<String>();
    assert_eq!(solution(&input), "30".to_string()) 
} 