use std::collections::HashMap;

struct LightGrid{
    neighbour_map: HashMap<u32, Vec<u32>>
}
impl LightGrid{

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
    pub fn get_corners(&self) -> Vec<u32>{
        self.neighbour_map.iter()
                         .filter_map(
                             |(node, neighbours)| 
                             if neighbours.len() == 2 
                                 {Some(*node)} 
                             else {None})
                         .collect::<Vec<u32>>()
    }

    fn have_two_common_neighbours(&self, light_node1: u32, light_node2: u32)-> bool{
        self.neighbour_map.get(&light_node1).unwrap().iter().filter(|neighbour| self.neighbour_map.get(&light_node2).unwrap().contains(neighbour)).count() == 2
    }
    fn have_three_common_distance2_neighbours(&self, light_node1: u32, light_node2: u32)-> bool{
        let far_neighbours1 = self.neighbour_map.get(&light_node1).unwrap().iter().flat_map(|neighbour| self.neighbour_map.get(neighbour).unwrap()).collect::<Vec<&u32>>();
        let far_neighbours2 = self.neighbour_map.get(&light_node2).unwrap().iter().flat_map(|neighbour| self.neighbour_map.get(neighbour).unwrap()).collect::<Vec<&u32>>();
        //Note that we are double counting one of the neighbours
        far_neighbours1.iter().filter(|&neighbour| far_neighbours2.contains(neighbour)).count() == 4
    }
    fn get_opposite_cornering_neighbour(&self, cornering_neighbour:Option<u32>, light_node:&u32) -> Option<u32>{
        let light_node_neighbours: &Vec<u32> = self.neighbour_map.get(light_node).unwrap();
        if light_node_neighbours.len() == 2 && cornering_neighbour.is_none() {
            let neighbours0: &Vec<u32> = self.neighbour_map.get(&light_node_neighbours[0]).unwrap();
            let neighbours1: &Vec<u32> = self.neighbour_map.get(&light_node_neighbours[1]).unwrap();
            return Some(*neighbours0.iter().find(|candidate| neighbours1.contains(candidate) && candidate != &light_node ).unwrap());
        }
        if cornering_neighbour.is_none() || light_node_neighbours.len() < 4{
            return None
        }
        let cornering_neighbour = cornering_neighbour.unwrap();

        light_node_neighbours.iter()
                             .flat_map(
                                |&neighbour| 
                                self.neighbour_map.get(&neighbour)
                                                  .unwrap())
                             .find(
                                move |&&far_neighbour| 
                                    self.have_two_common_neighbours(far_neighbour, *light_node) 
                                    && self.have_three_common_distance2_neighbours(cornering_neighbour, far_neighbour)
                             )
                             .copied()
    }

    pub fn get_diagonal(&self, corner:&u32) -> Vec<u32>{
        let mut diagonal = Vec::<u32>::new();
        let mut previous_diagonal_neighbour = None;
        let mut next_diagonal_neighbour = *corner;
        diagonal.push(next_diagonal_neighbour);
        while let Some(following_diagonal_neighbour) = self.get_opposite_cornering_neighbour(previous_diagonal_neighbour, &next_diagonal_neighbour){
            previous_diagonal_neighbour = Some(next_diagonal_neighbour);
            next_diagonal_neighbour = following_diagonal_neighbour;
            diagonal.push(following_diagonal_neighbour);
        }
        diagonal
    }
}

pub fn solution(input: &str) -> String { 
    let light_grid = LightGrid::new(input);
    let diagonal = light_grid.get_diagonal(&light_grid.get_corners()[0]);
    let center_light = diagonal[diagonal.len()/2];
    format!("{center_light}") 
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
    assert_eq!(solution(&input), "6".to_string()) 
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
    let light_grid = LightGrid::new(&input);
    assert_eq!(light_grid.get_opposite_cornering_neighbour(None, &4), Some(6)) 
} 
#[test] 
fn custom_test2() { 
    let input:String = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
.chars().collect::<String>();
    let light_grid = LightGrid::new(&input);
    assert_eq!(light_grid.get_opposite_cornering_neighbour(Some(4), &6), Some(7)) 
} 
#[test] 
fn custom_test3() { 
    let input:String = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
.chars().collect::<String>();
    let light_grid = LightGrid::new(&input);
    assert!(light_grid.have_three_common_distance2_neighbours(4,7)) 
} 
#[test] 
fn custom_test4() { 
    let input:String = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
21-22,11
22-23,12
23-24,13
24-25,14
25-26
26-27,14
27-28,15
28-29,16
29-17
11-12,2
12-13,9
13-14,4
14-15
15-16,4
16-17,1
17-3
"
.chars().collect::<String>();
    assert_eq!(solution(&input), "4".to_string()) 
} 
#[test] 
fn custom_test5() { 
    let input:String = 
"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
21-22,11
22-23,12
23-24,13
24-25,14
25-26
26-27,14
27-28,15
28-29,16
29-17
11-12,2
12-13,9
13-14,4
14-15
15-16,4
16-17,1
17-3
"
.chars().collect::<String>();
    let light_grid = LightGrid::new(&input);
    assert!(light_grid.have_three_common_distance2_neighbours(29,4));
    assert!(light_grid.have_two_common_neighbours(16,4))
} 