use crate::utils::Grid;

const TREE: char = '#';
const PLOT: char = '.';

fn is_grid_aligned_square(top_left:&(i32, i32), top_right:&(i32, i32), grid: &Grid<char>) -> bool{
    let top_side_vector: (i32, i32) = (top_right.0 - top_left.0, top_right.1 - top_left.1);
    let left_side_vector: (i32, i32) = (-top_side_vector.1, top_side_vector.0);
    let bottom_left: &(i32, i32) = &(top_left.0 + left_side_vector.0, top_left.1 + left_side_vector.1);
    let bottom_right: &(i32, i32) = &(bottom_left.0 + top_side_vector.0, bottom_left.1 + top_side_vector.1);
    [top_left, top_right, bottom_left, bottom_right].iter().all(|pos| grid.get(pos.0, pos.1).unwrap_or(&PLOT) == &TREE)
}

pub fn solution(input: &str) -> String { 
    let grid: Grid<char> = Grid::new(input.lines().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>());
    let trees: Vec<(i32, i32)> = grid.iter_flat()
                                     .filter(|&(x,y)| 
                                             grid.get(x,y).unwrap() == &TREE)
                                     .collect::<Vec<(i32, i32)>>();
    let top_edges: Vec<((i32, i32), (i32, i32))> = trees.iter()
                                                        .flat_map(|&tree1| 
                                                                  (tree1.0+1..grid.width).flat_map(|x| (tree1.1..grid.height).map(move |y| (x,y)).filter(|&(x,y)| grid.get(x,y).unwrap() == &TREE))
                                                        .map(|tree2: (i32, i32)| 
                                                             (tree1, tree2))
                                                        .collect::<Vec<((i32, i32), (i32, i32))>>())
                                         .collect::<Vec<((i32, i32), (i32, i32))>>();
    let number_of_squares: u32 = top_edges.iter()
                                           .filter(|&&tree_pair| 
                                                   is_grid_aligned_square(&tree_pair.0, &tree_pair.1, &grid))
                                           .count() as u32;
    format!("{number_of_squares}") 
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
".#...
....#
.....
#....
...#."
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test3() { 
    let input:String = 
"..#..
.....
#...#
.....
..#.."
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test4() { 
    let input:String = 
"....#..
.......
#......
.......
......#
.......
..#...."
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test5() { 
    let input:String = 
"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "6".to_string()) 
} 
#[test] 
fn basic_test6() { 
    let input:String = 
"..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
.chars().collect::<String>();
    assert_eq!(solution(&input), "6".to_string()) 
} 
#[test] 
fn basic_test7() { 
    let input:String = 
"#.###
.##.#
##.##
.#.#.
.##.#"
.chars().collect::<String>();
    assert_eq!(solution(&input), "5".to_string()) 
} 
#[test] 
fn basic_test8() { 
    let input:String = 
"#######
#######
#######
#######
#######
#######
#######"
.chars().collect::<String>();
    assert_eq!(solution(&input), "196".to_string()) 
} 