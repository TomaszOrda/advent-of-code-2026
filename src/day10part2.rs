use std::{cmp::Ordering, collections::{BinaryHeap, HashMap, HashSet, VecDeque}};

use crate::utils::Grid;

const CRYSTAL: char = '#';
const _PATH: char   = '.';
const ROBOT: char   = '@';
const SHELTER: char = 'S';

type Coordinate = (i32, i32);

enum Direction{
    Up,
    Left,
    Right,
    Down
}
impl Direction{
    pub fn to_delta(&self) -> (i32, i32){
        match self{
            Direction::Up    => ( 0,-1),
            Direction::Left  => (-1, 0),
            Direction::Right => ( 1, 0),
            Direction::Down  => ( 0, 1),
        }
    }
    pub fn all_directions()-> [Direction; 4]{
        [Direction::Up, Direction::Left, Direction::Right, Direction::Down]
    }
}

#[derive(Clone)]
struct RobotsState<'a>{
    robot_region:&'a RobotRegion,
    positions: Vec<Coordinate>,
    steps_taken: u64
}
impl<'a> RobotsState<'a> {
    fn _min_distance_from_start(&self)-> u64{
        self.positions.iter().enumerate().map(|(id, pos)| (pos.0 - self.robot_region.robots[id].0 + pos.1 - self.robot_region.robots[id].1) as u64).min().unwrap()
    }
    fn _max_shortest_path_to_shelter(&self)-> u64{
        self.positions.iter().map(|pos| self.robot_region.shortest_path_to_shelter(*pos)).min().unwrap()
    }
    fn max_distance_to_shelter(&self)-> u64{
        self.positions.iter().map(|pos| self.robot_region.distances_to_shelter[*pos]).max().unwrap()
    }
    fn expected_cost(&self)->i32{
        self.steps_taken as i32 + self.max_distance_to_shelter() as i32
    }
}
impl Ord for RobotsState<'_>{
    fn cmp(&self, other: &Self) -> Ordering{
        self.expected_cost().cmp(&other.expected_cost()).reverse()
    }
}
impl PartialOrd for RobotsState<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
impl PartialEq for RobotsState<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.positions == other.positions && self.steps_taken == other.steps_taken
    }
}
impl Eq for RobotsState<'_> {}

struct RobotRegion{
    grid:Grid<char>,
    robots:Vec<Coordinate>,
    distances_to_shelter:Grid<u64>
}
impl RobotRegion{
    pub fn new(map: &[String])->Self{
        let grid: Grid<char> = Grid::new(map.iter().map(|line| line.chars().collect::<Vec<char>>()).collect());
        Self{
            distances_to_shelter: Self::get_distances_to_shelter(map, &grid),
            robots: grid.iter_flat().filter(|&(x,y)| grid.get(x,y).unwrap() == &ROBOT ).collect(),
            grid,
        }
    }
    fn get_distances_to_shelter(map: &[String], grid: &Grid<char>) -> Grid<u64>{
        let mut distances_to_shelter: Grid<u64> = Grid::new(map.iter().map(|line| line.chars().map(|_| u64::MAX).collect::<Vec<u64>>()).collect());
        let shelters:Vec<(i32, i32)> = grid.iter_flat().filter(|&(x,y)| grid.get(x,y).unwrap() == &SHELTER ).collect();
        let mut stack: VecDeque<((i32, i32), u64)> = shelters.iter().map(|pos| (*pos, 0)).collect();
        let mut visited: HashSet<Coordinate> = HashSet::new();
        while let Some((pos, distance)) = stack.pop_front(){
            if grid.get(pos.0, pos.1).unwrap() == &CRYSTAL{
                continue;
            }
            if visited.contains(&pos){
                continue
            }
            distances_to_shelter[pos] = distance;
            visited.insert(pos);
            let new_distance = distance + 1;
            for neighbour in grid.neighbouring_positions(pos.0, pos.1){
                stack.push_back((neighbour, new_distance));
            }
        };
        distances_to_shelter
    }

    pub fn shortest_instructions_to_shelter_broadcasted(&self)->u64{
        if self.robots.len()==1{
            self.shortest_path_to_shelter(self.robots[0])
        }else{
            self.shortest_path_to_shelter_broadcasted(&self.robots)
        }
    }

    fn shortest_path_to_shelter_broadcasted(&self, start:&[Coordinate]) -> u64{
        let mut priority_queue: BinaryHeap<RobotsState> = BinaryHeap::new();
        priority_queue.push(RobotsState{robot_region: self, positions:start.to_vec(), steps_taken:0});
        let mut visited: HashMap<Vec<Coordinate>, u64> = HashMap::new();
        while let Some(state) = priority_queue.pop(){
            if visited.get(&state.positions).unwrap_or(&u64::MAX) <= &state.steps_taken{
                continue
            }
            if state.positions.iter().all(|pos| self.grid.get(pos.0, pos.1).unwrap() == &SHELTER){
                return state.steps_taken
            }
            if state.positions.iter().any(|pos| self.grid.get(pos.0, pos.1).unwrap() == &CRYSTAL){
                continue;
            }
            visited.insert(state.positions.clone(), state.steps_taken);
            for delta in Direction::all_directions().iter().map(Direction::to_delta){
                let new_state = self.advance_robots(delta, &state);
                if visited.get(&new_state.positions).unwrap_or(&u64::MAX) <= &new_state.steps_taken{
                    continue;
                }
                priority_queue.push(new_state);
            }
        }
        panic!();
    }
    fn advance_robots<'a>(&'a self, delta:Coordinate, state:&RobotsState)->RobotsState<'a>{
        RobotsState{
            positions: state.positions.iter().map(|pos| if self.grid.get(pos.0+delta.0, pos.1+delta.1).unwrap() != &CRYSTAL {(pos.0+delta.0, pos.1+delta.1)} else {*pos}).collect(),
            robot_region: self,
            steps_taken:state.steps_taken+1
        }
    }

    fn shortest_path_to_shelter(&self, start:Coordinate) -> u64{
        return self.distances_to_shelter[start];
    }

}

pub fn solution(input: &str) -> String { 
    let robot_regions_maps = input.lines().map(|line| line.to_string()).collect::<Vec<String>>().split(|line| line.is_empty()).map(|lines| lines.to_vec()).collect::<Vec<Vec<String>>>();
    let robot_regions = robot_regions_maps.iter().map(|map| RobotRegion::new(map)).collect::<Vec<RobotRegion>>();
    format!("{}",robot_regions.iter().map(|robot_region| robot_region.shortest_instructions_to_shelter_broadcasted() ).product::<u64>()) 
} 
 
#[test] 
fn basic_test1() { 
    let input:String = 
"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"
.chars().collect::<String>();
    assert_eq!(solution(&input), (21).to_string()) 
} 
#[test] 
fn basic_test2() { 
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
    assert_eq!(solution(&input), (21*16*34).to_string()) 
} 