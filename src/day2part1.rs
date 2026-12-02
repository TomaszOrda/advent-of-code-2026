
const MAP: &str = "roygbv";

fn next_position_of_color(pos:usize, color:char) -> usize{
    let color_position_in_pattern = MAP.find(color).unwrap();
    let closest_position_of_color: usize = MAP.len()*pos.div_euclid(MAP.len()) + color_position_in_pattern;
    if closest_position_of_color <= pos {closest_position_of_color+MAP.len()} else {closest_position_of_color}
}
fn distance_traveled(program: &str, pos:usize)-> u32{
    if program.is_empty(){
        return 0
    }
    let next_color: char = program.chars().next().unwrap();
    let destination: usize = next_position_of_color(pos, next_color);
    let distance_next_step: u32 = pos.abs_diff(destination) as u32;
    distance_next_step + distance_traveled(&program[1..], destination)
}

pub fn solution(input: &str) -> String { 
    let robots_program: &str = input;

    format!("{}",distance_traveled(robots_program, 0)) 
} 
 
#[test] 
fn basic_test_01() { 
    let input:String = 
"o"
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test_02() { 
    let input:String = 
"ob"
.chars().collect::<String>();
    assert_eq!(solution(&input), "4".to_string()) 
} 
#[test] 
fn basic_test_03() { 
    let input:String = 
"obb"
.chars().collect::<String>();
    assert_eq!(solution(&input), "10".to_string()) 
} 
#[test] 
fn basic_test_04() { 
    let input:String = 
"obbv"
.chars().collect::<String>();
    assert_eq!(solution(&input), "11".to_string()) 
} 
#[test] 
fn basic_test_05() { 
    let input:String = 
"obbvb"
.chars().collect::<String>();
    assert_eq!(solution(&input), "16".to_string()) 
} 
#[test] 
fn basic_test_1() { 
    let input:String = 
"roygbv"
.chars().collect::<String>();
    assert_eq!(solution(&input), "11".to_string()) 
} 
#[test] 
fn basic_test_2() { 
    let input:String = 
"vbgyor"
.chars().collect::<String>();
    assert_eq!(solution(&input), "30".to_string()) 
} 
#[test] 
fn basic_test_3() { 
    let input:String = 
"vvvvvv"
.chars().collect::<String>();
    assert_eq!(solution(&input), "35".to_string()) 
} 