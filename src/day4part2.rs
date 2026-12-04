const BROKEN_BAR: char = '?';

fn can_be_printed_with_instruction_of_length(damaged_barcode: &Vec<char>, instruction_length: &usize) -> bool{
    let instruction = (0..=*instruction_length).map(|id| damaged_barcode[id..].iter().step_by(*instruction_length).find(|&&color| color!=BROKEN_BAR).unwrap_or(&BROKEN_BAR));
    instruction.enumerate()
               .all(
                |(id, printed_color)|{
                    damaged_barcode[id..].iter().step_by(*instruction_length).all(|color| color==&BROKEN_BAR || color == printed_color)
                }
            )
}

fn smallest_print_instruction(damaged_barcode: &Vec<char>) -> usize{
    (1..=damaged_barcode.len())
        .find(
            |instruction_length: &usize| 
            can_be_printed_with_instruction_of_length(damaged_barcode, instruction_length) )
        .unwrap()
}

pub fn solution(input: &str) -> String { 
    let damaged_barcode = &input.lines().collect::<String>().chars().collect::<Vec<char>>();
    format!("{}",smallest_print_instruction(damaged_barcode)) 
} 
 
#[test] 
fn basic_test() { 
    let input:String = 
"rgbrgbrgbr"
.chars().collect::<String>();
    assert_eq!(solution(&input), "3".to_string())  
} 
#[test] 
fn basic_test1() { 
    let input:String = 
"?rv"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2".to_string()) 
} 
#[test] 
fn basic_test2() { 
    let input:String = 
"???bg?v??"
.chars().collect::<String>();
    assert_eq!(solution(&input), "4".to_string()) 
} 
#[test] 
fn basic_test3() { 
    let input:String = 
"???b?????"
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test4() { 
    let input:String = 
"???"
.chars().collect::<String>();
    assert_eq!(solution(&input), "1".to_string()) 
} 
#[test] 
fn basic_test5() { 
    let input:String = 
"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
.chars().collect::<String>();
    assert_eq!(solution(&input), "16".to_string()) 
} 
#[test] 
fn custom_test() { 
    let input:String = 
"rv"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2".to_string()) 
} 