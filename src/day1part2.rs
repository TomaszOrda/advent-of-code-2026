use std::collections::HashMap;

 
pub fn solution(input: &str) -> String { 
    let mut things: Vec<(u32, u32)> = input.lines()
        .map(|line: &str| line.parse::<u32>().unwrap())
        .fold(HashMap::new(), |mut acc, id| {acc.insert(id, *acc.get(&id).unwrap_or(&0)+1); return acc})
        .into_iter()
        .collect::<Vec<(u32, u32)>>();
    things.sort_by(|thing1, thing2| thing1.1.cmp(&thing2.1));
    let thingamabobs = things[0];
    let thingamajigs = things[1];
    let screws = things[2];
    format!("{}",thingamabobs.0 * thingamajigs.0 * screws.0) 
} 
 
#[test] 
fn basic_test() { 
    let input:String = 
"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
.chars().collect::<String>();
    assert_eq!(solution(&input), "193050".to_string()) 
} 