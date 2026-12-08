use std::collections::HashMap;

type Node = String;

fn instruction_to_node(instruction: &str)->Node{
    instruction.split_whitespace().next().unwrap().to_string()
}

fn str_to_coordinate(string_representation: &str) -> Coordinate{
    let mut parts = string_representation.split(',');
    (parts.next().unwrap().parse::<i32>().unwrap(), parts.next().unwrap().parse::<i32>().unwrap())
}

type Coordinate = (i32, i32);

enum Position{
    Between(Node, Node),
    Explicit(Coordinate),
    Delta(Coordinate, Node)
}
impl Position{
    pub fn new(instruction: &str)-> Self{
        let words = instruction.split_whitespace().collect::<Vec<&str>>();
        if instruction.contains("at"){
            return Position::Explicit(str_to_coordinate(words[3]))
        }
        if instruction.contains("from"){
            return Position::Delta(str_to_coordinate(words[2]), words[4].to_string())
        }
        if instruction.contains("between"){
            return Position::Between(words[3].to_string(), words[5].to_string())
        }
        
        panic!("Unknown instruction!");
    }
}

struct Instructions(HashMap<Node, Position>);
impl Instructions{
    pub fn new(instructions: &str) -> Self{
        Self(instructions.lines().map(|instruction| (instruction_to_node(instruction), Position::new(instruction))).collect())
    }

    pub fn get_coordinate(&self, node: &Node) -> Coordinate{
        match self.0.get(node){
            Some(Position::Between(node1, node2 )) => Self::between(&self.get_coordinate(node1), &self.get_coordinate(node2)),
            Some(Position::Delta(delta_coordinate, node )) => Self::sum(delta_coordinate, &self.get_coordinate(node)),
            Some(Position::Explicit(coordinate)) => *coordinate,
            None => panic!("Unknown node!")
        }
    }

    fn between(coordinate1: &Coordinate, coordinate2: &Coordinate) -> Coordinate{
        ((coordinate1.0 + coordinate2.0)/2, (coordinate1.1 + coordinate2.1)/2)
    }

    fn sum(coordinate1: &Coordinate, coordinate2: &Coordinate) -> Coordinate{
        ((coordinate1.0 + coordinate2.0), (coordinate1.1 + coordinate2.1))
    }
}

pub fn solution(input: &str) -> String { 
    let instructions = Instructions::new(input);
    let shovel: Node = "SHOVEL".to_string();
    let shovel_position = instructions.get_coordinate(&shovel);
    format!("{},{}",shovel_position.0, shovel_position.1) 
} 

#[test] 
fn basic_test() { 
    let input:String = 
"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
.chars().collect::<String>();
    assert_eq!(solution(&input), "10185,13797".to_string()) 
}
