use std::collections::{HashMap, HashSet};

use crate::utils::Grid;


fn _get_coordinates_at_distance(node:(i32, i32), distance:i32) -> HashSet<(i32, i32)>{
    (-distance..=distance).flat_map(|x| [distance-x.abs(), -(distance-x.abs())].iter().map(move |y| (node.0+x, node.1+y)).collect::<Vec<(i32, i32)>>()).collect()
}

fn _triangulate(measurements: Vec<((i32, i32), i32)>) -> Vec<(i32, i32)>{
    let candidate_sets = measurements.iter().take(3).map(|&(node, distance)| _get_coordinates_at_distance(node, distance)).collect::<Vec<HashSet<(i32, i32)>>>();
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

    pub fn get_diagonal(&self, starting_node:&u32, previous_node:Option<&u32>) -> Vec<u32>{
        let mut diagonal = Vec::<u32>::new();
        let mut previous_diagonal_neighbour = previous_node.cloned();
        let mut next_diagonal_neighbour = *starting_node;
        diagonal.push(next_diagonal_neighbour);
        while let Some(following_diagonal_neighbour) = self.get_opposite_cornering_neighbour(previous_diagonal_neighbour, &next_diagonal_neighbour){
            previous_diagonal_neighbour = Some(next_diagonal_neighbour);
            next_diagonal_neighbour = following_diagonal_neighbour;
            diagonal.push(following_diagonal_neighbour);
        }
        diagonal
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
    pub fn _distance(&self, light_node1: u32, light_node2: u32) -> i32{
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
    pub fn get_neighbours(&self, node:&u32) -> Vec<u32>{
        self.neighbour_map.get(node).unwrap().clone()
    }
    pub fn get_cornering_neighbours(&self, node:&u32) -> Vec<u32>{
        self.get_neighbours(node)
            .iter()
            .flat_map(|neighbour| 
                self.get_neighbours(neighbour))
            .filter(|cornering_neighbour| 
                self.have_two_common_neighbours(*node, *cornering_neighbour))
            .collect()
    }
}

struct LightGrid{
    grid: Grid<u32>,
    x_flip: bool,
    y_flip: bool,
    rotate_90: bool,
    x_shift: i32,
    y_shift: i32
}
impl LightGrid{
    fn define_grid_translation(&mut self, orientation_lights: &[(u32, (i32, i32))]) -> &Self{
        for rotate_90 in [true, false]{
            
            let orientation_vector = (orientation_lights[0].1.0 - orientation_lights[1].1.0, orientation_lights[0].1.1 - orientation_lights[1].1.1);

            self.rotate_90 = rotate_90;
            let orientation_light_0_image: (i32, i32) = self.grid.iter_flat().find(|&pos| self.grid[pos] == orientation_lights[0].0).map(|pos| if self.rotate_90 {(pos.1, -pos.0)} else {pos}).unwrap();
            let orientation_light_1_image: (i32, i32) = self.grid.iter_flat().find(|&pos| self.grid[pos] == orientation_lights[1].0).map(|pos| if self.rotate_90 {(pos.1, -pos.0)} else {pos}).unwrap();
            let orientation_vector_local: (i32, i32) = (orientation_light_0_image.0 - orientation_light_1_image.0, orientation_light_0_image.1 - orientation_light_1_image.1);

            self.x_flip = orientation_vector.0.signum() != orientation_vector_local.0.signum();
            self.y_flip = orientation_vector.1.signum() != orientation_vector_local.1.signum();

            self.x_shift = orientation_lights[0].1.0 - if self.x_flip {-1} else {1} * orientation_light_0_image.0;
            self.y_shift = orientation_lights[0].1.1 - if self.y_flip {-1} else {1} * orientation_light_0_image.1;
            if orientation_lights.iter().any(|(light, pos)| self.find_node(*light) != *pos){
                continue;
            }
            return self;
        };
        panic!()
    }
    pub fn new(light_map: LightMap, orientation_lights: &[(u32, (i32, i32))])->Self{
        let diagonal = light_map.get_diagonal(&light_map.get_corners()[0], None);
        let mut grid = Grid::<u32>::new(vec![vec![0; diagonal.len()]; diagonal.len()]);
        diagonal.iter().enumerate().for_each(|(x,y)| grid[(x as i32,x as i32)] = *y);
        let second_diagonal_node_1 = light_map.get_neighbours(&diagonal[0]).first().cloned().unwrap();
        let second_diagonal_node_2 = light_map.get_cornering_neighbours(&second_diagonal_node_1).iter().copied().find(|cornering_neighbour| !light_map.get_neighbours(&diagonal[0]).contains(cornering_neighbour)).unwrap();
        
        let second_diagonal = light_map.get_diagonal(&second_diagonal_node_2, Some(&second_diagonal_node_1));
        [second_diagonal_node_1].iter().chain(second_diagonal.iter()).enumerate().for_each(|(x,y)| grid[(x as i32+1,x as i32)] = *y);


        let square_grid_side = grid.width;
        Self::fill_from_diagonal(&mut grid, (2..square_grid_side).map(|x| (x,x-2)).collect(), &light_map);
        Self::fill_from_diagonal(&mut grid, (1..square_grid_side).map(|x| (x-1,x)).collect(), &light_map);
        let mut result = Self{
            grid,
            x_flip:false,
            y_flip:false,
            rotate_90:false,
            x_shift:0,
            y_shift:0
        };
        result.define_grid_translation(orientation_lights);
        result
    }
    fn transform_local_position_to_global(&self, local_position:(i32,i32))->(i32, i32){
        let local_position = if self.rotate_90 {(local_position.1,-local_position.0)} else {local_position};
        let x = if self.x_flip {-1} else {1} * local_position.0 + self.x_shift;
        let y = if self.y_flip {-1} else {1} * local_position.1 + self.y_shift;
        (x,y)
    }
    fn fill_from_diagonal(grid: &mut Grid<u32>, initial_positions: Vec<(i32, i32)>, light_map: &LightMap){
        let mut stack: Vec<(i32, i32)> = initial_positions.clone();
        while let Some(position) = stack.pop(){
            if grid.get(position.0, position.1) != Some(&0){
                continue;
            }
                let filled_neigbhours = grid.neighbouring_positions(position.0, position.1).iter().filter(|neighbour| grid[**neighbour]!=0).copied().collect::<Vec<(i32, i32)>>();
                grid[position] = *light_map.get_neighbours(&grid[filled_neigbhours[0]]).iter().find(|node| light_map.get_neighbours(&grid[filled_neigbhours[1]]).contains(node) && grid.get(position.0-1, position.1-1) != Some(node) && grid.neighbouring_positions(position.0, position.1).iter().all(|position| grid.neighbouring_positions(position.0, position.1).iter().all(|pos| grid[*pos] != **node))).unwrap();
                stack.push((position.0+1,position.1));
                stack.push((position.0,position.1+1));

            
        }
    }
    fn find_node(&self, node:u32)-> (i32,i32){
        let local_node_pos = self.grid.iter_flat().find(|pos| self.grid[*pos] == node).unwrap();
        self.transform_local_position_to_global(local_node_pos)
    }
}

pub fn solution(input: &str) -> String { 
    let orientation_lights: [(u32, (i32, i32)); 3] = if input.len() < 1000 {[(1,(11,20)), (2,(10,22)), (3,(12,20))]} else {[(1,(47,30)), (2,(29,59)), (3,(56,35))]};
    let target_light = if input.len() < 1000 {7} else {2026};
    let light_map = LightMap::new(input);
    let light_grid: LightGrid = LightGrid::new(light_map, &orientation_lights);
    let position_of_2026: (i32, i32) = light_grid.find_node(target_light);
    format!("{},{}",position_of_2026.0,position_of_2026.1) 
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
    assert_eq!(solution(&input), "12,22".to_string()) 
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
    assert_eq!(light_map._distance(6, 7), 2);
    assert_eq!(light_map._distance(7, 5), 1);
    assert_eq!(light_map._distance(3, 9), 3);
}
#[test] 
fn custom_test2() { 
    assert_eq!(_get_coordinates_at_distance((3,3), 1), [(3,4), (3,2), (4,3), (2,3)].iter().copied().collect());
} 