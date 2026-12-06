use std::fs::{self, OpenOptions};

const TEMPLATE_SKELETON: &str = r#"
pub fn solution(input: &str) -> String { 
 
    format!("{input:?}",) 
} 

// #[test] 
// fn basic_test() { 
//     let input:String = 
// ""
// .chars().collect::<String>();
//     assert_eq!(solution(&input), "".to_string()) 
// }
"#;
fn get_data_path(day:u32) -> String{
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join(format!("data/day{day}.txt")).to_string_lossy().to_string()
}
fn get_solution_path(day:u32, part:u32) -> String{
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join(format!("src/day{day}part{part}.rs")).to_string_lossy().to_string()
}

fn create_file_if_missing(path: &str, contents: &str) -> std::io::Result<()>{
    match OpenOptions::new().write(true).create_new(true).open(path){
        Ok(mut f) => std::io::Write::write_all(&mut f, contents.as_bytes()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}
fn create_dir_if_doesnt_exists(path: &str){
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let full_path = root.join(path);
    if !fs::exists(&full_path).unwrap(){
        fs::create_dir(&full_path).unwrap()
    }
}

fn get_solution_day_part() -> Vec<(u32, u32)>{
    (1..=12).flat_map(|day| 
                      (1..=2).map(move |part| (day, part)))
            .filter(|&(day, part)| (day,part) != (12, 2))
            .collect()
}

fn create_missing_data_placeholders(){
    create_dir_if_doesnt_exists("data");
    (1..=12).for_each(|day| create_file_if_missing(&get_data_path(day), "").unwrap());
}

fn create_missing_solutions_placeholders(){
    create_dir_if_doesnt_exists("src");
    get_solution_day_part().iter().for_each(
                |&(day, part)| 
                create_file_if_missing(&get_solution_path(day, part), TEMPLATE_SKELETON).unwrap()
            );
}

fn main() {
    create_missing_data_placeholders();
    create_missing_solutions_placeholders();
}