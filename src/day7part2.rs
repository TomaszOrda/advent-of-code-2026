use std::collections::{HashMap, HashSet};

type Node = String;

fn instruction_to_node(instruction: &str)->Node{
    instruction.split_whitespace().next().unwrap().to_string()
}

fn str_to_coordinate(string_representation: &str) -> Coordinate{
    let mut parts = string_representation.split(',');
    (parts.next().unwrap().parse::<i32>().unwrap(), parts.next().unwrap().parse::<i32>().unwrap())
}

type Coordinate = (i32, i32);

const EPS: f32 = 0.001;
struct Matrix{
    matrix: Vec<Vec<f32>>,
    constants: Vec<(f32, f32)>
}
impl Matrix{
    pub fn gaussian_eliminate(&mut self){
        //https://en.wikipedia.org/wiki/Gaussian_elimination
        let m = self.matrix.len();
        let n = self.matrix[0].len();
        let mut h = 0;
        let mut k = 0;
        while h < m && k < n{
            let i_max = self.matrix.iter().enumerate().skip(h).max_by(|r1, r2| r1.1[k].abs().partial_cmp(&r2.1[k].abs()).unwrap()).unwrap().0;
            if self.matrix[i_max][k].abs() < EPS{
                k +=1;
            }else{
                self.swap_row(h, i_max);
                for i in (0..h).chain(h+1..m){
                    let f = self.matrix[i][k] / self.matrix[h][k];
                    self.matrix[i][k] = 0.0;
                    for j in k+1..n{
                        self.matrix[i][j] -= self.matrix[h][j] * f;
                    }
                    self.constants[i].0 -= self.constants[h].0*f;
                    self.constants[i].1 -= self.constants[h].1*f;

                }
                self.constants[h].0 /= self.matrix[h][k];
                self.constants[h].1 /= self.matrix[h][k];
                self.matrix[h][k] = 1.0;

                h+=1;
                k+=1;
            }

        }
    }
    fn swap_row(&mut self, i:usize, j:usize){
        self.matrix.swap(i,j);
        self.constants.swap(j, i);
    }
    pub fn get_value(&self, id:usize)->Option<Coordinate>{
        let row = self.matrix.iter().enumerate().find(|row| (row.1[id] - 1.0).abs()< EPS && row.1.iter().filter(|val| val.abs() > EPS).count() == 1 );
        row?;
        let result_f32 = self.constants[row.unwrap().0];
        Some((result_f32.0 as i32, result_f32.1 as i32))
    }
}

#[derive(Clone, Debug)]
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

struct Instructions(Vec<(Node, Position)>);
impl Instructions{
    pub fn new(instructions: &str) -> Self{
        Self(instructions.lines().map(|instruction| (instruction_to_node(instruction), Position::new(instruction))).collect())
    }

    pub fn get_coordinate(&self, node: &Node) -> Coordinate{
        let id = self.nodes_numbered().iter().find(|(_, numbered_node)| numbered_node == node).unwrap().0;
        let mut matrix = self.to_matrix();
        matrix.gaussian_eliminate();
        matrix.get_value(id).unwrap()
    }

    fn nodes_numbered(&self)->Vec<(usize, Node)>{
        let nodes_set: HashSet<String> = self.0
            .iter()
            .flat_map(|(node, position)| 
                match position { 
                    Position::Between(node1, node2) => vec![node, node1, node2], 
                    Position::Delta(_delta, node_from )=>vec![node, node_from],
                    _=>vec![node] 
                })
            .cloned()
            .collect::<HashSet<Node>>();
        let mut nodes: Vec<Node> = nodes_set.iter().cloned().collect();
        nodes.sort();
        nodes.iter().enumerate().map(|(n, node)| (n, node.clone())).collect()
    }

    pub fn to_matrix(&self) -> Matrix{
        let nodes: Vec<(usize, String)> = self.nodes_numbered();
        let node_to_number: HashMap<Node, usize> = nodes.iter().map(|(n,node)| (node.clone(), *n)).collect();
        Matrix{ 
            matrix: self.0.iter()
             .map(|(node, position )|{
                Self::instruction_to_matrix_row((node.clone(), position.clone()), &node_to_number)
             }).map(|x| x.0).collect(),
            constants: self.0.iter()
             .map(|(node, position)|{
                Self::instruction_to_matrix_row((node.clone(), position.clone()), &node_to_number)
             }).map(|x| x.1).collect(),
        }

    }

    fn instruction_to_matrix_row(instruction: (Node, Position), node_to_number: &HashMap<Node, usize>)->(Vec<f32>, (f32,f32)){
        let mut result = vec![0.0; node_to_number.len()];
        
        result[*node_to_number.get(&instruction.0).unwrap()] = 1.0;
        let c:(f32, f32) = match instruction.1{
            Position::Explicit((x,y)) => {
                (x as f32, y as f32)
            },
            Position::Delta(delta, node_from ) => {
                result[*node_to_number.get(&node_from).unwrap()] = -1.0;
                (delta.0 as f32, delta.1 as f32)
            }
            Position::Between(node1, node2) => {
                result[*node_to_number.get(&node1).unwrap()] = -0.5;
                result[*node_to_number.get(&node2).unwrap()] = -0.5;
                (0 as f32, 0 as f32)
            }
        };
        (result,c)
    }
}

pub fn solution(input: &str) -> String { 
    let instructions = Instructions::new(input);
    let shovel: Node = "X".to_string();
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
X is between F and C
F is at 9960,13817
D is between E and B"
.chars().collect::<String>();
    assert_eq!(solution(&input), "10185,13797".to_string()) 
}

#[test] 
fn custom_test1() { 
    let mut matrix: Matrix = Matrix{
        matrix: vec![vec![1.0,-3.0,1.0],vec![2.0,-8.0,8.0],vec![-6.0,3.0,-15.0]],
        constants: vec![(4.0,4.0), (-2.0,-2.0), (9.0, 9.0)]
    };
    matrix.gaussian_eliminate();
    assert_eq!(matrix.get_value(2), Some((-2,-2)))
}

