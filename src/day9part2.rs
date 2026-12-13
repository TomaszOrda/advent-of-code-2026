use std::{collections::{HashSet, VecDeque}, fmt, time::{Duration, Instant}};

use crate::utils::Grid;

type Coordinate = (i32,i32);

struct CircuitFillState{
    inserted_trace_id:usize,
    filled_positions: HashSet<Coordinate>
}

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
}

#[derive(PartialEq, Hash, Eq, Clone,Debug)]
enum Trace{
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
    Broken,
    Empty
}
impl Trace {
    pub fn new(trace:&char)-> Self{
        match trace{
            '|' => Trace::Vertical,
            '-' => Trace::Horizontal,
            'F' => Trace::DownRight,
            '7' => Trace::DownLeft,
            'L' => Trace::UpRight,
            'J' => Trace::UpLeft,
            '#' => Trace::Broken,
            '.' => Trace::Empty,
            _ => panic!("Unknown trace!")
        }
    }
    pub fn base_print_time(&self) -> u64{
        match self{
            Trace::Vertical   => 2,
            Trace::Horizontal => 3,
            Trace::DownRight  => 5,
            Trace::DownLeft   => 7,
            Trace::UpRight    => 11,
            Trace::UpLeft     => 13,
            Trace::Broken     => 0,
            Trace::Empty      => 0,
        }
    }
    pub fn connected_directions(&self)->Option<[Direction;2]>{
        match self{
            Trace::Vertical   => Some([Direction::Up, Direction::Down]),
            Trace::Horizontal => Some([Direction::Left, Direction::Right]),
            Trace::DownRight  => Some([Direction::Down, Direction::Right]),
            Trace::DownLeft   => Some([Direction::Down, Direction::Left]),
            Trace::UpRight    => Some([Direction::Up, Direction::Right]),
            Trace::UpLeft     => Some([Direction::Up, Direction::Left]),
            Trace::Broken     => None,
            Trace::Empty      => None
        }
    }
}
impl fmt::Display for Trace{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}",
            match self{
            Trace::Vertical   => '|',
            Trace::Horizontal => '-',
            Trace::DownRight  => 'F',
            Trace::DownLeft   => '7',
            Trace::UpRight    => 'L',
            Trace::UpLeft     => 'J',
            Trace::Broken     => '#',
            Trace::Empty      => '.'
        })
    }
}

struct Mainboard{
    grid: Grid<Trace>,
    traces_to_fill:Vec<Coordinate>,
    number_of_broken_traces:usize
}
impl Mainboard{
    pub fn new(mainboard_sketch: &str)->Self{
        let grid = Grid::<Trace>::new(mainboard_sketch.lines()
                                                          .map(
                                                            |line| 
                                                            line.chars()
                                                                .map(|c| Trace::new(&c))
                                                                .collect::<Vec<Trace>>())
                                                          .collect::<Vec<Vec<Trace>>>());
        Self{
            grid:grid.clone(),
            traces_to_fill: grid.iter_flat().filter(|pos| grid.get(pos.0, pos.1).unwrap() == &Trace::Empty).collect(),
            number_of_broken_traces: grid.iter_flat().filter(|pos| grid.get(pos.0, pos.1).unwrap() == &Trace::Broken).count()
        }
    }
    pub fn repair_as_much_as_certain(&mut self, only_traces_to_fill:bool)-> HashSet<Coordinate>{
        let mut inserted: HashSet<Coordinate> = HashSet::new();
        let mut repair_next_stack: VecDeque<(i32, i32)> = if only_traces_to_fill {self.traces_to_fill.iter().map(|&(x,y)| (x,y)).collect()} else {self.grid.iter_flat().collect()};
        while let Some(pos) = repair_next_stack.pop_front(){
            if !self.is_empty_trace(pos.0, pos.1){
                continue
            }
            if self.traces_to_place(pos.0, pos.1).len() != 1{
                continue;
            }
            *self.grid.get_mut(pos.0, pos.1).unwrap() = self.traces_to_place(pos.0, pos.1).first().unwrap().clone();
            inserted.insert(pos);
            for delta in [(1,0), (-1,0), (0,1), (0,-1)]{
                let new_pos = (pos.0 +delta.0, pos.1 + delta.1);
                if self.traces_to_place(new_pos.0, new_pos.1).len() == 1{
                    repair_next_stack.push_back(new_pos)
                }
            }
        }
        inserted
    }
    fn get_initial_trace(&self)-> Coordinate{
        self.grid.iter_flat().filter(|&pos| self.grid[pos] != Trace::Empty && self.grid[pos] != Trace::Broken).next().unwrap()
    }
    pub fn repair_a_few_more(&mut self){
        let mut repair_next_stack: Vec<(i32, i32)> = self.traces_to_fill.iter().map(|&(x,y)| (x,y)).collect();
        while let Some(pos) = repair_next_stack.pop(){
            let actual_traces_to_place = self.traces_to_place(pos.0, pos.1).iter().filter_map(|trace| self.try_placing(pos, trace.clone())).collect::<Vec<Trace>>();
            if actual_traces_to_place.len()==1{
                *self.grid.get_mut(pos.0, pos.1).unwrap() = actual_traces_to_place[0].clone();
                self.repair_as_much_as_certain(true);
                // self.sort_traces_to_fill();
                return self.repair_a_few_more()
            }
        }
    }
    fn try_placing(&mut self, pos:Coordinate, trace:Trace)->Option<Trace>{
        *self.grid.get_mut(pos.0, pos.1).unwrap() = trace.clone();
        let mut inserted_traces = self.repair_as_much_as_certain(true);
        inserted_traces.insert(pos);
        if self.has_short_circuit(&inserted_traces){
            for &filled_pos in &inserted_traces{
                *self.grid.get_mut(filled_pos.0, filled_pos.1).unwrap() = Trace::Empty;
            }
            return None
        }
        for &filled_pos in &inserted_traces{
            *self.grid.get_mut(filled_pos.0, filled_pos.1).unwrap() = Trace::Empty;
        }
        Some(trace)
    }

    fn sort_traces_to_fill(&mut self){
        let mut traces_to_fill: Vec<(i32, i32)> = self.grid.iter_flat().filter(|pos| self.grid.get(pos.0, pos.1).unwrap() == &Trace::Empty).collect();
        traces_to_fill.sort_by_key(|a| self.get_neighbouring_empty_traces_transitive(*a).len());
        self.traces_to_fill = traces_to_fill;
    }

    fn get_neighbouring_empty_traces_transitive(&self, initial_empty_position:(i32, i32))->HashSet<(i32, i32)>{
        let mut stack: VecDeque<(i32, i32)> = vec![initial_empty_position].into();
        let mut result: HashSet<(i32, i32)> = HashSet::new();
        while let Some(pos) = stack.pop_front(){
            if result.contains(&pos) || !self.is_empty_trace(pos.0, pos.1){
                continue;
            }
            result.insert(pos);
            for neighbour in self.grid.neighbouring_positions(pos.0, pos.1).iter().map(|delta| (pos.0 + delta.0, pos.1+delta.1)){
                stack.push_back(neighbour)
            }
        }
        result
    }

    fn is_one_circuit(&self)-> bool{
        self.circuit_length(self.get_initial_trace()).unwrap_or(0) == self.grid.width as usize*self.grid.height as usize - self.number_of_broken_traces
    }
    fn _can_be_one_circuit(&self)-> bool{
        let mut visited: HashSet<Coordinate> = HashSet::new();
        let mut stack: Vec<Coordinate> = vec![self.get_initial_trace()];
        while let Some(pos) = stack.pop(){
            if visited.contains(&pos){
                continue;
            }
            visited.insert(pos);
            for neighbour in self.grid.neighbouring_positions(pos.0, pos.1){
                if self.grid.get(neighbour.0, neighbour.1).unwrap() != &Trace::Broken{
                    stack.push(neighbour);
                }
            }
        }

        visited.len() == self.grid.width as usize*self.grid.height as usize - self.number_of_broken_traces
    }
    fn get_well_connected_traces(&self, pos:Coordinate)->Vec<Coordinate>{
        self.grid.get(pos.0, pos.1).unwrap().connected_directions().unwrap().iter().map(Direction::to_delta).map(|delta| (pos.0+delta.0, pos.1+delta.1))
            .filter(|neighbour| self.grid.get(neighbour.0, neighbour.1).unwrap() != &Trace::Broken && self.grid.get(neighbour.0, neighbour.1).unwrap() != &Trace::Empty ).collect()
    }
    fn circuit_length(&self, starting_node: (i32,i32))-> Option<usize>{
        let mut visited: HashSet<(i32, i32)> = HashSet::<(i32, i32)>::new();
        let mut current_node = starting_node;
        loop{
            visited.insert(current_node);
            if visited.len()>3 && self.get_well_connected_traces(current_node).iter().find(|pos| pos == &&starting_node).is_some(){
                return Some(visited.len())
            }
            let neighbour = self.get_well_connected_traces(current_node).iter().cloned().find(|pos| !visited.contains(pos));
            if let Some(neighbour) = neighbour {
                current_node = neighbour;
            }else{
                break;
            }
        }
        None
    }
    fn has_short_circuit(&self, starting_nodes: &HashSet<(i32,i32)>)-> bool{
        let mut visited: HashSet<(i32, i32)> = HashSet::<(i32, i32)>::new();
        for &starting_node in starting_nodes{
            let mut previous_node: Option<(i32, i32)> = None;
            let mut current_node = starting_node;
            if visited.contains(&current_node){
                continue;
            }
            loop{
                visited.insert(current_node);
                let neighbours = self.get_well_connected_traces(current_node);
                if  current_node != starting_node && previous_node != Some(starting_node) && neighbours.contains(&starting_node){
                    return self.grid.width as usize*self.grid.height as usize - self.number_of_broken_traces != visited.len()
                }
                
                let neighbour = 
                    neighbours
                    .iter()
                    .find(|pos| 
                        Some(**pos) != previous_node && !visited.contains(*pos));
                if neighbour.is_none(){
                    break;
                }
                previous_node = Some(current_node);
                current_node = *neighbour.unwrap();
            }
        }
        false
    }


    fn next_empty_trace(&self)-> Option<Coordinate>{
        self.traces_to_fill.iter()
                           .filter(|pos| 
                                self.grid
                                    .get(pos.0,pos.1)
                                    .unwrap() == &Trace::Empty)
                           .min_by_key(|&pos| 
                                self.traces_to_place(pos.0, pos.1).len())
                           .copied()
    }

    pub fn is_possible(&self)->bool{
        self.traces_to_fill.iter().all(|pos| self.grid.get(pos.0,pos.1).unwrap() != &Trace::Empty || !self.traces_to_place(pos.0, pos.1).is_empty())
    }
    pub fn get_closed_circuit_print_time(&mut self)->u64{
        let start: Instant = Instant::now();
        let mut timeout: Duration = Duration::from_micros(10);
        let mut fill_stack: Vec<CircuitFillState> = vec![];
        let mut next_trace_id:usize = 0;
        let grid_backup = self.grid.clone();
        loop{
            let pos: Option<(i32, i32)> = self.next_empty_trace();
            if pos.is_none(){
                if self.is_one_circuit(){
                    return self.get_print_time()
                }else{
                    let previous_fill = fill_stack.pop().unwrap();
                    next_trace_id = previous_fill.inserted_trace_id+1;
                    for filled_pos in previous_fill.filled_positions{
                        *self.grid.get_mut(filled_pos.0, filled_pos.1).unwrap() = Trace::Empty;
                    }
                    continue;
                }
            }
            let pos: (i32, i32) = pos.unwrap();
            let next_trace_shape = self.traces_to_place(pos.0, pos.1).get(next_trace_id).cloned();
            if next_trace_shape.is_none(){
                let previous_fill: CircuitFillState = fill_stack.pop().unwrap();
                next_trace_id = previous_fill.inserted_trace_id+1;
                for filled_pos in previous_fill.filled_positions{
                    *self.grid.get_mut(filled_pos.0, filled_pos.1).unwrap() = Trace::Empty;
                }
                continue;
            }
            *self.grid.get_mut(pos.0, pos.1).unwrap() = next_trace_shape.unwrap();
            let mut inserted_traces = self.repair_as_much_as_certain(true);
            inserted_traces.insert(pos);
            if !self.is_possible() || self.has_short_circuit(&inserted_traces){
                for &filled_pos in &inserted_traces{
                    *self.grid.get_mut(filled_pos.0, filled_pos.1).unwrap() = Trace::Empty;
                }
                next_trace_id+=1;
                continue;
            }
            fill_stack.push(CircuitFillState { inserted_trace_id: next_trace_id , filled_positions: inserted_traces });
            next_trace_id=0;
            
            if Instant::now().duration_since(start) > timeout{
                self.grid = grid_backup.clone();
                self.shuffle_traces_to_fill();
                fill_stack.clear();
                timeout*=2;
            }
        }
    }
    fn shuffle_traces_to_fill(&mut self){
        for i in 0..self.traces_to_fill.len(){
            let swap_id = (i + self.traces_to_fill[i].0 as usize ) % self.traces_to_fill.len();
            self.traces_to_fill.swap(i, swap_id);
        }
    }

    fn traces_to_place(&self, x:i32, y:i32)-> Vec<Trace>{
        if !self.is_empty_trace(x, y){
            return Vec::new()
        }
        if self.must_place_trace(x, y).is_some(){
            return self.must_place_trace(x, y).iter().cloned().collect()
        }
        let mut traces_that_cannot_be_placed: HashSet<Trace> = HashSet::new();
        if [Trace::Broken, Trace::Horizontal, Trace::UpLeft, Trace::UpRight].contains(self.grid.get(x, y-1).unwrap_or(&Trace::Broken)){
            traces_that_cannot_be_placed.insert(Trace::Vertical);
            traces_that_cannot_be_placed.insert(Trace::UpLeft);
            traces_that_cannot_be_placed.insert(Trace::UpRight);
        }
        if [Trace::Broken, Trace::Horizontal, Trace::DownLeft, Trace::DownRight].contains(self.grid.get(x, y+1).unwrap_or(&Trace::Broken)){
            traces_that_cannot_be_placed.insert(Trace::Vertical);
            traces_that_cannot_be_placed.insert(Trace::DownLeft);
            traces_that_cannot_be_placed.insert(Trace::DownRight);
        }
        if [Trace::Broken, Trace::Vertical, Trace::UpLeft, Trace::DownLeft].contains(self.grid.get(x-1, y).unwrap_or(&Trace::Broken)){
            traces_that_cannot_be_placed.insert(Trace::Horizontal);
            traces_that_cannot_be_placed.insert(Trace::UpLeft);
            traces_that_cannot_be_placed.insert(Trace::DownLeft);
        }
        if [Trace::Broken, Trace::Vertical, Trace::UpRight, Trace::DownRight].contains(self.grid.get(x+1, y).unwrap_or(&Trace::Broken)){
            traces_that_cannot_be_placed.insert(Trace::Horizontal);
            traces_that_cannot_be_placed.insert(Trace::DownRight);
            traces_that_cannot_be_placed.insert(Trace::UpRight);
        }
        [Trace::Vertical, Trace::Horizontal, Trace::DownLeft, Trace::DownRight, Trace::UpLeft, Trace::UpRight].iter().filter(|trace| !traces_that_cannot_be_placed.contains(trace)).cloned().collect()
    }

    fn must_place_trace(&self, x:i32, y:i32) -> Option<Trace>{
        let entered_from_top: bool = [Trace::Vertical, Trace::DownLeft, Trace::DownRight].contains(self.grid.get(x, y-1).unwrap_or(&Trace::Broken));
        let entered_from_bottom: bool = [Trace::Vertical, Trace::UpLeft, Trace::UpRight].contains(self.grid.get(x, y+1).unwrap_or(&Trace::Broken));
        let entered_from_left: bool = [Trace::Horizontal, Trace::DownRight, Trace::UpRight].contains(self.grid.get(x-1, y).unwrap_or(&Trace::Broken));
        let entered_from_right: bool = [Trace::Horizontal, Trace::DownLeft, Trace::UpLeft].contains(self.grid.get(x+1, y).unwrap_or(&Trace::Broken));
        if entered_from_top && entered_from_bottom && !entered_from_left && !entered_from_right{
            return Some(Trace::Vertical)
        }
        if entered_from_top && !entered_from_bottom && entered_from_left && !entered_from_right{
            return Some(Trace::UpLeft)
        }
        if entered_from_top && !entered_from_bottom && !entered_from_left && entered_from_right{
            return Some(Trace::UpRight)
        }
        if !entered_from_top && entered_from_bottom && entered_from_left && !entered_from_right{
            return Some(Trace::DownLeft)
        }
        if !entered_from_top && entered_from_bottom && !entered_from_left && entered_from_right{
            return Some(Trace::DownRight)
        }
        if !entered_from_top && !entered_from_bottom && entered_from_left && entered_from_right{
            return Some(Trace::Horizontal)
        }
        None
    }

    fn is_empty_trace(&self, x:i32, y:i32) -> bool{
        self.grid.get(x, y).unwrap_or(&Trace::Broken) == &Trace::Empty
    }

    pub fn get_print_time(&self)->u64{
        self.grid.iter_flat().map(|(x,y)| Self::trace_print_time(x, y, self.grid.get(x,y).unwrap())).sum::<u64>()
    }

    fn trace_print_time(x:i32, y:i32, trace:&Trace)->u64{
        let position_factor = (1 + x*1000 + y) as u64;
        trace.base_print_time() * position_factor
    }
}

pub fn solution(input: &str) -> String { 
    let mut mainboard = Mainboard::new(input);
    mainboard.repair_as_much_as_certain(false);
    mainboard.sort_traces_to_fill();
    mainboard.repair_a_few_more();
    mainboard.repair_a_few_more();
    mainboard.repair_a_few_more();
    mainboard.sort_traces_to_fill();
    format!("{}",mainboard.get_closed_circuit_print_time()) 
} 
 
#[test] 
fn basic_test1() { 
    let input:String = 
"...#..
......
F...F.
L..7..
......
...#.."
.chars().collect::<String>();
    assert_eq!(solution(&input), "662985".to_string()) 
} 
#[test] 
fn basic_test2() { 
    let input:String = 
"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."
.chars().collect::<String>();
    assert_eq!(solution(&input), "2663193".to_string()) 
} 