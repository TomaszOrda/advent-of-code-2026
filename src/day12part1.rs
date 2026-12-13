use std::collections::{HashMap, HashSet};
use itertools::Itertools;

use crate::utils::Grid;

const WALL:char = '#';
const _EMPTY_SPACE:char = '.';

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Direction{
    Up,
    Left,
    Right,
    Down
}
impl Direction{
    pub fn _to_delta(&self) -> (i32, i32){
        match self{
            Direction::Up    => ( 0,-1),
            Direction::Left  => (-1, 0),
            Direction::Right => ( 1, 0),
            Direction::Down  => ( 0, 1),
        }
    }
    pub fn reverse(&self) -> Self{
        match self{
            Direction::Up    => Direction::Down ,
            Direction::Left  => Direction::Right ,
            Direction::Right => Direction::Left ,
            Direction::Down  => Direction::Up ,
        }
    }
}
impl From<(i32,i32)> for Direction {
    fn from(coordinate:Coordinate) -> Self {
        match coordinate{
            ( 0,-1) => Direction::Up   ,
            (-1, 0) => Direction::Left ,
            ( 1, 0) => Direction::Right,
            ( 0, 1) => Direction::Down ,
            _ => panic!()
        }
    }
}

struct Room{
    mundane_layout:Grid<char>,
    recursive_layout:Grid<char>
}
impl Room{
    pub fn new(lines_mundane_layout: Vec<String>, lines_recursive_layout: Vec<String>)->Self{
        Self { 
            mundane_layout: Grid::new(lines_mundane_layout.iter().map(|line| line.chars().collect::<Vec<char>>()).collect()), 
            recursive_layout: Grid::new(lines_recursive_layout.iter().map(|line| line.chars().collect::<Vec<char>>()).collect()) 
        }
    }
    pub fn mundane_distance(&self, start:Direction, end:Direction)->Option<u64>{
        let mut stack: Vec<((i32, i32), u64)> = vec![(self.direction_of_entry_to_coordinate(start),1)];
        let final_coordinate: (i32, i32) = self.direction_of_entry_to_coordinate(end);
        let mut visited: HashSet<Coordinate> = HashSet::new();
        while let Some((pos, distance)) = stack.pop(){
            if self.mundane_layout[pos]==WALL || visited.contains(&pos){
                continue;
            }
            visited.insert(pos);
            if pos == final_coordinate{
                return Some(distance)
            }
            for neighbouring_state in self.mundane_layout.neighbouring_positions(pos.0, pos.1).iter().map(|neighbour| (*neighbour, distance+1)){
                stack.insert(0, neighbouring_state);
            }
        }
        None
    }
    fn direction_of_entry_to_coordinate(&self,dir:Direction)->(i32,i32){
        match dir{
            Direction::Up => (self.mundane_layout.width /2,0),
            Direction::Down => (self.mundane_layout.width /2,self.mundane_layout.height-1),
            Direction::Left => (0,self.mundane_layout.height /2),
            Direction::Right => (self.mundane_layout.width-1,self.mundane_layout.height /2),
        }
    }
}

type Coordinate = (i32,i32);


fn recursive_distance(start:Direction, end:Direction, room_indentifier:&char, rooms:&HashMap<char, Room>, recursive_expansions_left:u8, memory:&mut HashMap<(Direction, Direction, char, u8), Option<u64>>)->Option<u64>{
    let outer_room = rooms.get(room_indentifier).unwrap();
    let memory_address = &(start, end, *room_indentifier, recursive_expansions_left);
    if let Some(entry) = memory.get(memory_address){
        return *entry
    }
    if recursive_expansions_left == 0{
        let result = rooms.get(room_indentifier).unwrap().mundane_distance(start, end);
        memory.insert(*memory_address, result);
        return result
    }

    let mut stack: Vec<((i32, i32), Direction, u64)> = vec![(outer_room.direction_of_entry_to_coordinate(start), start, 0)];
    let mut visited: HashSet<Coordinate> = HashSet::new();
    let final_coordinate: (i32, i32) = outer_room.direction_of_entry_to_coordinate(end);
    while let Some((pos, direction_of_entry, distance)) = stack.pop(){
        let inner_room_id: char = outer_room.recursive_layout[pos];
        if visited.contains(&pos){
            continue;
        }
        visited.insert(pos);
        if pos == final_coordinate{
            let distance_traveled = recursive_distance(direction_of_entry, end, &inner_room_id, rooms, recursive_expansions_left - 1, memory);
            if distance_traveled.is_none(){
                let result = None;
                memory.insert(*memory_address, result);
                return result
            }
            let result = Some(distance + distance_traveled.unwrap());
            memory.insert(*memory_address, result);
            return result
        }
        
        for neighbour in outer_room.recursive_layout.neighbouring_positions(pos.0, pos.1){
            let direction_of_exit = (-pos.0+neighbour.0, -pos.1+neighbour.1).into();
            let distance_traveled = recursive_distance(direction_of_entry,direction_of_exit, &inner_room_id, rooms, recursive_expansions_left - 1, memory);
            if distance_traveled.is_none(){
                continue;
            }
            let distance_traveled: u64 = distance_traveled.unwrap();
            stack.insert(0, (neighbour, direction_of_exit.reverse(), distance + distance_traveled));
        }
    }
    let result = None;
    memory.insert(*memory_address, result);
    result
}

fn schematic_parser(input:&str)->HashMap<char, Room>{
    input.lines()
         .chunk_by(|line| 
            line.is_empty())
         .into_iter()
         .filter_map(|(is_empty, line)| 
            if is_empty {None} else {Some(line)})
         .chunks(3)
         .into_iter()
         .map(|line| {
            let mut line_iter = line.into_iter();
            let id = line_iter.next().unwrap().next().unwrap().split("\"").nth(1).unwrap().chars().next().unwrap();
            let lines_recursive_layout: Vec<String> = line_iter.next().unwrap().map(|line| line.to_string()).collect::<Vec<String>>();
            let lines_mundane_layout: Vec<String> = line_iter.next().unwrap().map(|line| line.to_string()).collect::<Vec<String>>();
            (id, Room::new(lines_mundane_layout, lines_recursive_layout))
         }).collect::<HashMap<char, Room>>()
}

pub fn solution(input: &str) -> String { 
    let rooms = schematic_parser(input);

    format!("{}",recursive_distance(Direction::Left, Direction::Right, &'T', &rooms, 9, &mut HashMap::new()).unwrap()-1) 
} 
 
#[test] 
fn basic_test1() { 
    let input:String = 
r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#
.chars().collect::<String>();
    assert_eq!(recursive_distance(Direction::Left, Direction::Right, &'T', &schematic_parser(&input), 0, &mut HashMap::new()), Some(7));
} 
#[test] 
fn basic_test2() { 
    let input:String = 
r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#
.chars().collect::<String>();
    assert_eq!(recursive_distance(Direction::Left, Direction::Right, &'T', &schematic_parser(&input), 1, &mut HashMap::new()), Some(41));
} 
#[test] 
fn basic_test3() { 
    let input:String = 
r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#
.chars().collect::<String>();
    assert_eq!(solution(&input), "19472200".to_string()) 
} 