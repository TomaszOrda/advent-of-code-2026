use std::collections::HashSet;


type Display = String;
type DisplayNumber = u32;

#[derive(Debug)]
enum Button{
    App(u8),
    Mul(u8),
    Div(u8),
    Rep(u8,u8),
    Oct,
    Bksp
}
impl Button{
    pub fn press(&self, display: &Display) -> Display{
        let result = match self{
            Self::App(digit) => if display == "0" {digit.to_string()} else {format!("{display}{digit}")},
            Self::Mul(digit) => (display.parse::<DisplayNumber>().unwrap_or_default() * *digit as DisplayNumber).to_string(),
            Self::Div(digit) => (display.parse::<DisplayNumber>().unwrap_or_default() / *digit as DisplayNumber).to_string(),
            Self::Rep(digit1,digit2) => display.replace(&format!("{digit1}"), &format!("{digit2}")),
            Self::Oct => format!("{:o}", display.parse::<DisplayNumber>().unwrap_or_default()),
            Self::Bksp => if display.len()==1 {"0".to_string()} else {display.split_at(display.len()-1).0.to_string()}
        };
        if result.len()>4{
            return display.clone();
        }
        result
    }
    pub fn new(button_string: &str)->Self{
        let discriminator = button_string.replace(char::is_numeric, "");
        let number = button_string.replace(['[', ']', '-', '>','*', '/'], "").trim_matches(char::is_alphabetic).parse::<u8>().unwrap_or(0);
        match discriminator.as_str() {
            "[]"=> Button::App(number),
            "[*]" => Button::Mul(number),
            "[/]" => Button::Div(number),
            "[->]" => Button::Rep(number/10, number%10),
            "[oct]" => Button::Oct,
            "[bksp]" => Button::Bksp,
            _ => panic!("Unexpected button {button_string} with discriminator {discriminator}!")
        }
    }
}

#[derive(Clone)]
struct Microwave{
    display:Display
}
impl Microwave{
    pub fn new()-> Self{
        Self { display: "0".to_string() }
    }
    pub fn press(&self, button:&Button)->Microwave{
        Microwave { display: button.press(&self.display) }
    }
}

struct KeyPad{
    buttons: Vec<Button>
}

fn get_all_possible_combinations(key_pad: &KeyPad) -> HashSet<Display>{
    let mut combinations_found: HashSet<Display> = HashSet::new();
    let mut stack: Vec<Microwave> = [Microwave::new()].to_vec();
    while let Some(microwave) = stack.pop(){

        if combinations_found.contains(&microwave.display){
            continue;
        }
        key_pad.buttons.iter().for_each(
            |button| 
            stack.push(microwave.press(button).clone()));
        combinations_found.insert(microwave.display.clone());
    }
    combinations_found
}


pub fn solution(input: &str) -> String { 
    let buttons = input.split_whitespace().map(Button::new).collect::<Vec<Button>>();
    let key_pad = KeyPad { buttons };
    format!("{}",get_all_possible_combinations(&key_pad).iter().map(|display| display.parse::<DisplayNumber>().unwrap()).sum::<DisplayNumber>()) 
} 
 
#[test] 
fn basic_test() { 
    let input:String = 
"[9] [*9] [/2] [1->9] [oct] [bksp]"
.chars().collect::<String>();
    assert_eq!(solution(&input), "35332647".to_string()) 
} 
#[test] 
fn button_test_app() { 
    assert_eq!(Button::App(3).press(&"0".to_string()), "3".to_string());
    assert_eq!(Button::App(3).press(&"3".to_string()), "33".to_string());
}
#[test] 
fn button_test_mul() { 
    assert_eq!(Button::Mul(11).press(&"0".to_string()), "0".to_string());
    assert_eq!(Button::Mul(11).press(&"123".to_string()), "1353".to_string());
} 
#[test] 
fn button_test_div() { 
    assert_eq!(Button::Div(7).press(&"118".to_string()), "16".to_string());
    assert_eq!(Button::Div(7).press(&"16".to_string()), "2".to_string());
} 
#[test] 
fn button_test_rep() { 
    assert_eq!(Button::Rep(1, 8).press(&"101".to_string()), "808".to_string());
    assert_eq!(Button::Rep(0,8).press(&"0".to_string()), "8".to_string());
} 
#[test] 
fn button_test_oct() { 
    assert_eq!(Button::Oct.press(&"123".to_string()), "173".to_string());
    assert_eq!(Button::Oct.press(&"173".to_string()), "255".to_string());
} 
#[test] 
fn button_test_bksp() { 
    assert_eq!(Button::Bksp.press(&"26".to_string()), "2".to_string());
    assert_eq!(Button::Bksp.press(&"2".to_string()), "0".to_string());
} 