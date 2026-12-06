use std::collections::{HashMap, HashSet};


fn get_coordinates_at_distance(node:(i32, i32), distance:i32) -> HashSet<(i32, i32)>{
    (-distance..=distance).flat_map(|x| [distance-x.abs(), -(distance-x.abs())].iter().map(move |y| (node.0+x, node.1+y)).collect::<Vec<(i32, i32)>>()).collect()
}

fn triangulate(measurements: Vec<((i32, i32), i32)>) -> Vec<(i32, i32)>{
    let candidate_sets = measurements.iter().take(3).map(|&(node, distance)| get_coordinates_at_distance(node, distance)).collect::<Vec<HashSet<(i32, i32)>>>();
    candidate_sets[0].iter().filter(|candidate| candidate_sets[1].contains(*candidate) && candidate_sets[2].contains(*candidate)).copied().collect()
}
struct LightMap{
    neighbour_map: HashMap<u32, Vec<u32>>,
}
impl LightMap{

    pub fn new(neighbour_list:&str)-> Self{
        let mut neighbour_map: HashMap<u32, Vec<u32>> = HashMap::new();
        neighbour_list.lines()
         .map(|line| line.split('-').collect::<Vec<&str>>())
         .map(|line| (line[0].parse::<u32>().unwrap(), line[1].split(',').map(|neigbour| neigbour.parse::<u32>().unwrap())))
         .for_each(
            |neighbours_list|
            neighbours_list.1.for_each(
                |neighbour| {
                    neighbour_map.entry(neighbours_list.0).and_modify(|neighbours| neighbours.push(neighbour)).or_insert_with(|| [neighbour].to_vec()); 
                    neighbour_map.entry(neighbour).and_modify(|neighbours| neighbours.push(neighbours_list.0)).or_insert_with(|| [neighbours_list.0].to_vec()); 
                }
            )
        );

        Self { neighbour_map }
    }


    pub fn distance(&self, light_node1: u32, light_node2: u32) -> i32{
        let mut visited = HashSet::<u32>::new();
        let mut stack = Vec::<(u32, i32)>::new();
        stack.push((light_node1,0));
        while let Some((node, distance)) = stack.pop(){
            if visited.contains(&node){
                continue;
            }
            if node==light_node2{
                return distance
            }else{
                visited.insert(node);
                for &neighbour in self.neighbour_map.get(&node).unwrap(){
                    stack.insert(0,(neighbour, distance+1));
                }
            }
        }
        panic!();
    }
}

pub fn solution(input: &str) -> String { 
    let orientation_lights: [(u32, (i32, i32)); 3] = if input.len() < 1000 {[(1,(11,20)), (2,(10,22)), (3,(12,20))]} else {[(1,(47,30)), (2,(29,59)), (3,(56,35))]};
    let target_light = if input.len() < 1000 {7} else {2026};
    let light_map = LightMap::new(input);
    let candidate_sets = orientation_lights.iter().map(|orientation_light| (orientation_light.1, light_map.distance(orientation_light.0, target_light))).collect::<Vec<((i32, i32), i32)>>();
    let positions_of_2026 = triangulate(candidate_sets);
    format!("{:?}",positions_of_2026) 
} 
 
#[test] 
fn basic_test() { 
    let input:String = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
.chars().collect::<String>();
    assert_eq!(solution(&input), "[(12, 22)]".to_string()) 
}
#[test] 
fn custom_test1() { 
    let input:String = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
.chars().collect::<String>();
    let light_map: LightMap = LightMap::new(&input);
    assert_eq!(light_map.distance(6, 7), 2);
    assert_eq!(light_map.distance(7, 5), 1);
    assert_eq!(light_map.distance(3, 9), 3);
}
#[test] 
fn custom_test2() { 
    assert_eq!(get_coordinates_at_distance((3,3), 1), [(3,4), (3,2), (4,3), (2,3)].iter().copied().collect());
} 