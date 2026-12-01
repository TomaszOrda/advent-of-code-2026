use std::collections::HashMap;

 
pub fn solution(input: &str) -> String { 
    let mut things: Vec<(u32, u32)> = input.lines()
        .map(|line: &str| line.parse::<u32>().unwrap())
        .fold(HashMap::new(), |mut acc, id| {acc.insert(id, *acc.get(&id).unwrap_or(&0)+1); return acc})
        .into_iter()
        .collect::<Vec<(u32, u32)>>();
    things.sort_by(|thing1, thing2| thing2.1.cmp(&thing1.1));
    let contraptions = things[0];
    let gizmos = things[1];
    let aparatus = things[2];
    format!("{}",contraptions.0 * gizmos.0 * aparatus.0) 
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
    assert_eq!(solution(&input), "186276".to_string()) 
} 