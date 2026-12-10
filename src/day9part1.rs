use std::collections::HashSet;

use crate::utils::Grid;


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
}

struct Mainboard{
    grid: Grid<Trace>
}
impl Mainboard{
    pub fn new(mainboard_sketch: &str)->Self{
        Self{
            grid: Grid::<Trace>::new(mainboard_sketch.lines()
                                                          .map(
                                                            |line| 
                                                            line.chars()
                                                                .map(|c| Trace::new(&c))
                                                                .collect::<Vec<Trace>>())
                                                          .collect::<Vec<Vec<Trace>>>())
        }
    }
    pub fn repair_as_much_as_possible(&mut self){
        let mut repair_next_stack: Vec<(i32, i32)> = self.grid.iter_flat().collect();
        while let Some(pos) = repair_next_stack.pop(){
            if !self.is_empty_trace(pos.0, pos.1){
                continue
            }
            if self.traces_to_place(pos.0, pos.1).len() != 1{
                continue;
            }
            *self.grid.get_mut(pos.0, pos.1).unwrap() = self.traces_to_place(pos.0, pos.1).iter().next().unwrap().clone();
            for delta in [(1,0), (-1,0), (0,1), (0,-1)]{
                let new_pos = (pos.0 +delta.0, pos.1 + delta.1);
                if self.traces_to_place(new_pos.0, new_pos.1).len() == 1{
                    repair_next_stack.push(new_pos)
                }
            }
        }
    }

    fn traces_to_place(&self, x:i32, y:i32)-> HashSet<Trace>{
        if !self.is_empty_trace(x, y){
            return HashSet::new()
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
    mainboard.repair_as_much_as_possible();
    format!("{}",mainboard.get_print_time()) 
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
    assert_eq!(solution(&input), "290521".to_string()) 
} 
#[test] 
fn basic_test2() { 
    let input:String = 
"F-7
|#|
L-J"
.chars().collect::<String>();
    assert_eq!(solution(&input), "50104".to_string()) 
} 
#[test] 
fn basic_test3() { 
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
    assert_eq!(solution(&input), "1853455".to_string()) 
} 