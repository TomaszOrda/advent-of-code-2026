const SECURITY_PROTOCOL_PASSWORD_START_SHIFT: usize = 100000000000000;

struct PasswordGenerator{
    seed: Vec<char>
}
impl PasswordGenerator{
    pub fn new(seed: &str) -> Self{
        Self{
            seed: seed.chars().collect()
        }
    }
    fn generate_naively(&self, start: usize, length:usize) -> String{
        let mut extended_seed = self.seed.clone();
        for n in 0..{
            if extended_seed.len() >= start+length{
                break;
            }
            extended_seed.append(&mut extended_seed[n..=n+n].iter().copied().rev().collect())
        }
        extended_seed[start..start+length].iter().collect::<String>()

    }
    pub fn generate(&self, start: usize, length:usize) -> String{
        let (n1, _pos1) = self.get_iteration_and_position_that_generates_position(start);
        let (n2, pos2) = self.get_iteration_and_position_that_generates_position(start+length-1);
        if n2 - n1 >= 1{
            //Here we could branch the recursion into several paths, however this solution already works plenty fast enough
            //Perhaps even so that the early bail out from recursion to naive solution is beneficial. It would be a natural optimization for (much, much) bigger values of start.
            return self.generate_naively(start, length);
        }
        self.generate(pos2, length).chars().rev().collect()
    }

    fn get_iteration_and_position_that_generates_position(&self, pos:usize) -> (u64, usize){
        let delta: usize = 1 + 8*(pos - self.seed.len());
        let generation: u64 = ((1.0+(delta as f64).sqrt())/2.0).floor() as u64;
        let generated_password_start: usize = self.seed.len() + (generation * (generation-1)/2) as usize;
        let generator_position: usize = 2*generation as usize -2  - (pos - generated_password_start);
        (generation, generator_position)
    }

}

pub fn solution(input: &str) -> String { 
    let mut lines: std::str::Lines<'_> = input.lines();
    let seed: String = lines.next().unwrap().split_whitespace().nth(1).unwrap().chars().collect::<String>();
    let start: usize = (lines.next().unwrap().split_whitespace().nth(2).unwrap().to_string().parse::<i64>().unwrap()-1 + SECURITY_PROTOCOL_PASSWORD_START_SHIFT as i64) as usize;
    let length: usize = lines.next().unwrap().split_whitespace().nth(2).unwrap().to_string().parse::<usize>().unwrap();
    let password_generator: PasswordGenerator = PasswordGenerator::new(&seed);
    password_generator.generate(start, length).to_string()
} 
 
#[test] 
fn basic_test() { 
    let input:String = 
"Seed: abcde
Password start: 60
Password length: 8"
.chars().collect::<String>();
    assert_eq!(solution(&input), "edebcaac".to_string()) 
} 
#[test] 
fn basic_test2() { 
    let input:String = 
"Seed: abcde
Password start: -99999999999940
Password length: 8"
.chars().collect::<String>();
    assert_eq!(solution(&input), "dceacbed".to_string()) 
} 
#[test] 
fn basic_test3() { 
    let input:String = 
"Seed: abcde
Password start: -99999999999938
Password length: 8"
.chars().collect::<String>();
    assert_eq!(solution(&input), "eacbedea".to_string()) 
} 