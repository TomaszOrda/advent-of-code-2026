const BROKEN_BAR: char = '?';

fn can_be_printed_with_instruction_of_length(damaged_barcode: &str, instruction_length: &usize) -> bool{
    damaged_barcode.chars()
                   .enumerate()
                   .filter(|(_id, color)| color != &BROKEN_BAR)
                   .all(
                        |(id, printed_color)|
                        damaged_barcode[id..].chars().step_by(*instruction_length).all(|color2| color2==BROKEN_BAR || color2==printed_color))

}

fn smallest_print_instruction(damaged_barcode: &str) -> usize{
    (1..damaged_barcode.len()+1)
        .find(
            |instruction_length: &usize| 
            can_be_printed_with_instruction_of_length(damaged_barcode, instruction_length) )
        .unwrap()
}

pub fn solution(input: &str) -> String { 
    let damaged_barcodes = input.lines().collect::<Vec<&str>>();
    format!("{}",damaged_barcodes.iter().map(|damaged_barcode| smallest_print_instruction(damaged_barcode)).sum::<usize>()) 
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
"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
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