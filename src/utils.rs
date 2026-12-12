use std::fmt::Display;
use std::fmt;
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone)]
pub struct Grid<T> {
    pub map: Vec<Vec<T>>,
    pub height: i32,
    pub width: i32
}
impl<T> Grid<T> {
    pub fn new(map: Vec<Vec<T>>) -> Self {
        Self { height:map.len() as i32, width:map[0].len() as i32, map }
    }
    pub fn get(&self, x: i32, y: i32) -> Option<&T> {
        if x < 0 || y < 0 {
            return None;
        }
        if let Some(v) = self.map.get(y as usize) {
            v.get(x as usize)
        } else {
            None
        }
    }
    pub fn get_mut(&mut self, x: i32, y: i32) -> Option<&mut T> {
        if x < 0 || y < 0 {
            return None;
        }
        if let Some(v) = self.map.get_mut(y as usize) {
            v.get_mut(x as usize)
        } else {
            None
        }
    }
    pub fn iter_flat(&self)-> impl Iterator<Item = (i32,i32)>{
        (0..self.height).flat_map(|y| 
                                  (0..self.width).map(move |x, | (x,y)))
    }
    pub fn neighbouring_positions(&self, x: i32, y: i32) -> Vec<(i32,i32)>{
        [(-1,0), (1,0), (0,-1), (0,1)].iter().map(|delta| (x+delta.0, y+delta.1)).filter(|&(x,y)| self.get(x,y).is_some()).collect()
    }
}
impl<T: Display> fmt::Display for Grid<T>{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}",
        self.map
            .iter()
            .map(
                |horizontal_line| 
                horizontal_line.iter()
                               .map(
                                |element| 
                                element.to_string())
                               .collect::<String>())
            .reduce(
                |acc, line| 
                format!("{}\n{}", acc, line))
            .unwrap())
    }
}
impl<T> Index<(i32, i32)> for Grid<T>{
    type Output = T;
    fn index(&self, position: (i32, i32)) -> &Self::Output {
        self.get(position.0, position.1).unwrap()
    }
}
impl<T> IndexMut<(i32, i32)> for Grid<T>{
    fn index_mut(&mut self, position: (i32, i32)) -> &mut Self::Output {
        self.get_mut(position.0, position.1).unwrap()
    }
}