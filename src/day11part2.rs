use std::collections::{BTreeMap, HashSet};


#[derive(PartialEq, Eq, Clone, Copy)]
enum Condition{
    True,
    IfLessThan(i64),
    IfMoreThan(i64),
}
impl Condition{
    pub fn _eval(&self, acc:i64)->bool{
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
    pub fn split_range(&self, range: &Range, condition_value:bool)->Range{
        match self{
            Self::True => if condition_value {*range} else {Range::empty()},
            Self::IfLessThan(value) => 
                if condition_value { Range { start_inclusive: range.start_inclusive, 
                                             end_exclusive:   range.end_exclusive.min(*value)}} 
                else               { Range { start_inclusive: range.start_inclusive.max(*value), 
                                             end_exclusive:   range.end_exclusive}},
            Self::IfMoreThan(value) => 
                if condition_value { Range { start_inclusive: range.start_inclusive.max(*value+1), 
                                             end_exclusive:   range.end_exclusive}} 
                else               { Range { start_inclusive: range.start_inclusive, 
                                             end_exclusive:   range.end_exclusive.min(*value+1)}},
        }
    }
}

#[derive(Clone, Copy)]
enum Operation{
    Add(i64),
    Sub(i64)
}
impl Operation{
    pub fn eval(&self, acc:i64)->i64{
        match self{
            Self::Add(value) => Self::add_clamped_overflow(acc, *value),
            Self::Sub(value) => Self::sub_clamped_overflow(*value, acc)
        }
    }
    pub fn eval_range(&self, range:Range)->Range{
        match self{
            Operation::Add(_) =>Range { start_inclusive: self.eval(range.start_inclusive), end_exclusive: self.eval(range.end_exclusive) },
            Operation::Sub(_) =>Range { start_inclusive: Self::add_clamped_overflow(self.eval(range.end_exclusive), 1), end_exclusive: Self::add_clamped_overflow(self.eval(range.start_inclusive),1) }
        }
    }
    
    pub fn reverse_eval(&self, result_acc:i64)->i64{
        match self{
            Self::Add(value) => result_acc - *value,
            Self::Sub(value) => value - result_acc
        }
    }
    fn add_clamped_overflow(a:i64, b:i64)->i64{
        a.saturating_add(b)
    }
    fn sub_clamped_overflow(a:i64, b:i64)->i64{
        a.saturating_sub(b)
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Range{
    start_inclusive:i64,
    end_exclusive:i64
}
impl Range{
    pub fn _contains(&self, value:&i64)->bool{
        self.start_inclusive<= *value && *value <=self.end_exclusive
    }
    pub fn is_empty(&self) -> bool{
        self.end_exclusive<=self.start_inclusive
    }
    pub fn empty()->Self{
        Range { start_inclusive: 1, end_exclusive: 1 }
    }
    pub fn _overlaps(&self, other:&Self) -> bool{
        self.start_inclusive <= other.start_inclusive && other.start_inclusive < self.end_exclusive ||
        self.start_inclusive < other.end_exclusive && other.end_exclusive <= self.end_exclusive ||
        other.start_inclusive <= self.start_inclusive && self.start_inclusive < other.end_exclusive
    }
    pub fn _join_overlapping(&self, other:&Self)->Range{
        if !self._overlaps(other){
            panic!();
        }
        Range { start_inclusive: self.start_inclusive.min(other.start_inclusive), end_exclusive: self.end_exclusive.max(other.end_exclusive) }
    }

    fn _consolidate_ranges(ranges: &[Range]) -> Vec<Range>{
        let mut i = 0;
        let mut j = 1;
        let mut result = ranges.to_vec();
        result.sort_by_key(|range| range.start_inclusive);
        while i < ranges.len() && j < ranges.len(){
            if j<= i{
                j = i+1;
                continue
            }
            if result[i].is_empty() || result[i].end_exclusive <= result[j].start_inclusive{
                i+=1;
                continue;
            }
            if result[j].is_empty(){
                j+=1;
                continue;
            }
            if result[i]._overlaps(&result[j]){
                result[i] = result[i]._join_overlapping(&result[j]);
                result[j] = Range::empty();
                j+=1;
            }
        }
        result.iter().filter(|range| !range.is_empty()).copied().collect()
    }
}



#[derive(Clone, Copy)]
struct Instruction{
    operation: Operation,
    condition: Condition
}
impl Instruction{
    pub fn eval(&self, acc:i64)->i64{
        if self.condition._eval(acc){
            self.operation.eval(acc)
        }else{
            acc
        }
    }
    pub fn multi_evaluate(&self, ranges:&[Range])->Vec<Range>{
        let condition_true_ranges = ranges.iter().map(|range| self.condition.split_range(range, true)).map(|range| self.operation.eval_range(range));
        let condition_false_ranges = ranges.iter().map(|range| self.condition.split_range(range, false));
        condition_true_ranges.chain(condition_false_ranges).filter(|range| !range.is_empty()).collect()
    }
    pub fn new(instruction_line:&str) -> Self{
        let operation_string = instruction_line.split(" if ").next().unwrap();
        let condition_string = format!("if {}",instruction_line.split(" if ").nth(1).unwrap_or("True"));
        Self { operation: Operation::new(operation_string), condition: Condition::new(&condition_string) }
    }
    
    pub fn reverse_eval(&self, result_acc:HashSet<i64>)->HashSet<i64>{
        if self.condition==Condition::True{
            return result_acc.iter().map(|acc| self.operation.reverse_eval(*acc)).collect()
        }
        result_acc.into_iter()
                  .flat_map(|result_acc| {
                    let acc = self.operation.reverse_eval(result_acc);
                    [acc, result_acc].into_iter().filter(move |acc| self.eval(*acc) == result_acc)
                  }).collect()
    }
}



struct NorthPoleAssemblyInterpreter;
impl NorthPoleAssemblyInterpreter{
    pub fn _interpret(input: &str, initial_value:i64)->i64{
        let instructions = Self::to_instructions(input);
        instructions.iter()
                    .fold(
                        initial_value, 
                        |acc, operation|
                            operation.eval(acc))
    }
    pub fn number_of_arguments_producing(input: &str, final_value:i64)->usize{
        let instructions = Self::to_instructions(input);
        let midway = instructions.len()*55/100;
        let ranges_produced_midway = Self::ranges_produced(&instructions[..midway]);
        let mut reverse_midway_interepretaion: Vec<i64> = Self::reverse_interpret(&instructions[midway..],HashSet::from([ final_value])).iter().copied().collect::<Vec<i64>>();
        reverse_midway_interepretaion.sort();
        let reverse_midway_interepretaion: BTreeMap<i64,usize> = reverse_midway_interepretaion.iter().enumerate().map(|(i,x)|(*x,i)).collect();
        println!("To go through: {}", ranges_produced_midway.len());
        ranges_produced_midway.iter()
                              .map(|range| {
                                 (*reverse_midway_interepretaion.range(..range.end_exclusive).next_back().unwrap_or((&i64::MIN,&usize::MIN)).1 as i64 - *reverse_midway_interepretaion.range(..range.start_inclusive).next_back().unwrap_or((&0,&usize::MAX)).1 as i64).max(0) as usize
                                 })
                                                       .sum::<usize>()
    }
    pub fn ranges_produced(instructions: &[Instruction])->Vec<Range>{
        let range = Range{start_inclusive:i64::MIN, end_exclusive:i64::MAX};
        let ranges = vec![range];
        instructions.iter()
                    .fold(
                        ranges, 
                        move |acc, instruction|{
                            instruction.multi_evaluate(&acc)
                        })
    }
    
    pub fn reverse_interpret(instructions: &[Instruction], final_values:HashSet<i64>)->HashSet<i64>{
        let instructions: Vec<Instruction> = instructions.iter().rev().copied().collect();
        instructions.iter().enumerate()
                    .fold(
                        final_values, 
                        |acc, (_, instruction)|{
                            instruction.reverse_eval(acc)
                        })
    }
    fn to_instructions(input: &str)->Vec<Instruction>{
        input.lines().map(Instruction::new).collect()
    }
}

const ITEM_NUMBER: i64 = 2026;

pub fn solution(input: &str) -> String { 
    format!("{}",NorthPoleAssemblyInterpreter::number_of_arguments_producing(input, ITEM_NUMBER))
} 

#[test] 
fn basic_test1() { 
    let input:String = 
"acc = acc + 10 if acc < 2017"
.chars().collect::<String>();
    assert_eq!(solution(&input), "2".to_string()) 
} 
#[test] 
fn basic_test2() { 
    let input:String = 
"acc = acc + 10 if acc < 2017
acc = acc + 10 if acc < 2017"
.chars().collect::<String>();
    assert_eq!(solution(&input), "3".to_string()) 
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
    assert_eq!(solution(&input), "40".to_string()) 
} 
#[test] 
fn custom_test1() {
    let range = Range{start_inclusive:1, end_exclusive:9};
    assert_eq!(Condition::new("if acc < 5").split_range(&range, true), Range { start_inclusive:1, end_exclusive:5} );
    assert_eq!(Condition::new("if acc < 5").split_range(&range, false), Range { start_inclusive:5, end_exclusive:9} );
    assert_eq!(Condition::new("if acc > 5").split_range(&range, true), Range { start_inclusive:6, end_exclusive:9} );
    assert_eq!(Condition::new("if acc > 5").split_range(&range, false), Range { start_inclusive:1, end_exclusive:6} );
} 

#[test] 
fn custom_test2() {
    let range = Range{start_inclusive:1, end_exclusive:9};
    let empty_range = Range{start_inclusive:3, end_exclusive:3};
    assert!(!range.is_empty());
    assert!(empty_range.is_empty());
} 
#[test] 
fn custom_test3() {
    let range = Range{start_inclusive:1, end_exclusive:9};
    assert_eq!(Operation::Sub(100).eval_range(range), Range{ start_inclusive:92, end_exclusive:100});
} 
