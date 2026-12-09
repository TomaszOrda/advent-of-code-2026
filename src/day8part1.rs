struct PasswordGenerator{
    seed: Vec<char>,
    start: usize,
    length: usize
}
impl PasswordGenerator{
    pub fn new(description: &str) -> Self{
        let mut lines = description.lines();
        Self{
            seed: lines.next().unwrap().split_whitespace().nth(1).unwrap().chars().collect(),
            start: lines.next().unwrap().split_whitespace().nth(2).unwrap().to_string().parse::<usize>().unwrap()-1,
            length: lines.next().unwrap().split_whitespace().nth(2).unwrap().to_string().parse::<usize>().unwrap(),
        }
    }
    pub fn generate(&self) -> String{
        let mut extended_seed = self.seed.clone();
        for n in 0..{
            if extended_seed.len() >= self.start+self.length{
                break;
            }
            extended_seed.append(&mut extended_seed[n..=n+n].iter().copied().rev().collect())
        }
        extended_seed[self.start..self.start+self.length].iter().collect::<String>()

    }

}

pub fn solution(input: &str) -> String { 
    let password_generator: PasswordGenerator = PasswordGenerator::new(input);
    password_generator.generate().to_string()
} 
 
#[test] 
fn basic_test() { 
    let input:String = 
"Seed: abcde
Password start: 60
Password length: 8"
.chars().collect::<String>();
    assert_eq!(solution(&input), "dceacbed".to_string()) 
} 