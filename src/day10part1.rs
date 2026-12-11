use std::collections::{HashMap, HashSet};

use crate::utils::Grid;

const CRYSTAL: char = '#';
const _PATH: char   = '.';
const ROBOT: char   = '@';
const SHELTER: char = 'S';

type Coordinate = (i32, i32);

struct RobotRegion{
    grid:Grid<char>,
    robots:HashSet<Coordinate>
}
impl RobotRegion{
    pub fn new(map: &[String])->Self{
        let grid: Grid<char> = Grid::new(map.iter().map(|line| line.chars().collect::<Vec<char>>()).collect());
        Self{
            robots: grid.iter_flat().filter(|&(x,y)| grid.get(x,y).unwrap() == &ROBOT ).collect(),
            grid
        }
    }
    fn shortest_path_to_shelter(&self, start:Coordinate) -> u64{
        let mut stack: Vec<((i32, i32), u64)> = vec![(start,0)];
        let mut visited: HashMap<Coordinate, u64> = HashMap::new();
        while let Some((pos, distance)) = stack.pop(){
            if visited.get(&pos).unwrap_or(&u64::MAX) <= &distance{
                continue
            }
            if self.grid.get(pos.0, pos.1).unwrap() == &SHELTER{
                return distance
            }
            if self.grid.get(pos.0, pos.1).unwrap() == &CRYSTAL{
                continue;
            }
            let new_distance = distance + 1;
            visited.insert(pos, new_distance);
            for neighbour in self.grid.neighbouring_positions(pos.0, pos.1){
                stack.push((neighbour, new_distance));
            }
        }
        panic!();
    }
    
    pub fn minimal_instructions_to_move_all_robots_to_shelters(&self)->u64{
        self.robots.iter().map(|robot_pos| self.shortest_path_to_shelter(*robot_pos)).sum::<u64>()
    }
}

pub fn solution(input: &str) -> String { 
    let robot_regions_maps = input.lines().map(|line| line.to_string()).collect::<Vec<String>>().split(|line| line.is_empty()).map(|lines| lines.to_vec()).collect::<Vec<Vec<String>>>();
    let robot_regions = robot_regions_maps.iter().map(|robot_region_map: &Vec<String>| RobotRegion::new(robot_region_map)).collect::<Vec<RobotRegion>>();
    format!("{}",robot_regions.iter().map(|robot_region| robot_region.minimal_instructions_to_move_all_robots_to_shelters() ).product::<u64>()) 
} 
 
#[test] 
fn basic_test() { 
    let input:String = 
"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"
.chars().collect::<String>();
    assert_eq!(solution(&input), "48384".to_string()) 
} 