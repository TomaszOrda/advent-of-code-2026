enum Condition{
    True,
    IfLessThan(i64),
    IfMoreThan(i64),
}
impl Condition{
    pub fn eval(&self, acc:i64)->bool{
        match self{
            Self::True => true,
            Self::IfLessThan(value) => &acc < value,
            Self::IfMoreThan(value) => &acc > value,
        }
    }
    pub fn new(line: &str)->Self{
        if line == "if True"{
            return Self::True
        }
        let mut words = line.split_whitespace();
        let operation = words.nth(2).unwrap();
        let value = words.next().unwrap().parse::<i64>().unwrap();
        match operation{
            "<" => Self::IfLessThan(value),
            ">" => Self::IfMoreThan(value),
            _   => panic!("Unknown operation {operation}!")
        }
        
    }
}

enum Operation{
    Add(i64),
    Sub(i64)
}
impl Operation{
    pub fn eval(&self, acc:i64)->i64{
        match self{
            Self::Add(value) => acc + *value,
            Self::Sub(value) => value - acc
        }
    }
    pub fn new(line: &str)->Self{
        let words = line.split_whitespace().collect::<Vec<&str>>();
        let operation = words[3];
        match operation{
            "-" => Self::Sub(words[2].parse::<i64>().unwrap()),
            "+" => Self::Add(words[4].parse::<i64>().unwrap()),
            _   => panic!("Unknown operation {operation}!")
        }
    }
}
struct Instruction{
    operation: Operation,
    condition: Condition
}
impl Instruction{
    pub fn eval(&self, acc:i64)->i64{
        if self.condition.eval(acc){
            self.operation.eval(acc)
        }else{
            acc
        }
    }
    pub fn new(instruction_line:&str) -> Self{
        let operation_string = instruction_line.split(" if ").next().unwrap();
        let condition_string = format!("if {}",instruction_line.split(" if ").nth(1).unwrap_or("True"));
        Self { operation: Operation::new(operation_string), condition: Condition::new(&condition_string) }
    }
}



struct NorthPoleAssemblyInterpreter;
impl NorthPoleAssemblyInterpreter{
    pub fn interpret(input: &str, initial_value:i64)->i64{
        let instructions = Self::to_instructions(input);
        instructions.iter()
                    .fold(
                        initial_value, 
                        |acc, instruction|
                            instruction.eval(acc))
    }
    fn to_instructions(input: &str)->Vec<Instruction>{
        input.lines().map(Instruction::new).collect()
    }
}

const ITEM_NUMBER: i64 = 2026;

pub fn solution(input: &str) -> String { 
    format!("{}",NorthPoleAssemblyInterpreter::interpret(input, ITEM_NUMBER))
} 

#[test] 
fn basic_test1() { 
    let input:String = 
"acc = acc + 10 if acc < 2036"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2036".to_string()) 
} 
#[test] 
fn basic_test2() { 
    let input:String = 
"acc = acc + 10 if acc < 2036
acc = acc + 10 if acc < 2036"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2036".to_string()) 
} 
#[test] 
fn basic_test3() { 
    let input:String = 
"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"
.chars().collect::<String>();
    assert_eq!(solution(&input), "3545".to_string()) 
} 