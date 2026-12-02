
const MAP: &str = "roygbv";

fn rearange_program(program: &str) -> String{
    let mut rearanged_program = program.chars().collect::<Vec<char>>();
    rearanged_program.sort_by(|&color1, &color2| {
        if color1 == 'r' {return std::cmp::Ordering::Less}
        if color2 == 'r' {return std::cmp::Ordering::Greater}
        MAP.find(color2).cmp(&MAP.find(color1))
    });
    rearanged_program.iter().collect()
}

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

    format!("{}",distance_traveled(&rearange_program(robots_program), 0)) 
} 
 
#[test] 
fn basic_test_1() { 
    let input:String = 
"rybryb"
.chars().collect::<String>();
    assert_eq!(solution(&input), "32".to_string()) 
} 
#[test] 
fn basic_test_2() { 
    let input:String = 
"vrvbvg"
.chars().collect::<String>();
    assert_eq!(solution(&input), "33".to_string()) 
} 
#[test] 
fn basic_test_3() { 
    let input:String = 
"groovyyoyo"
.chars().collect::<String>();
    assert_eq!(solution(&input), "55".to_string()) 
} 
#[test] 
fn basic_test_4() { 
    let input:String = 
"roygbvroygbvroygbv"
.chars().collect::<String>();
    assert_eq!(solution(&input), "103".to_string()) 
} 