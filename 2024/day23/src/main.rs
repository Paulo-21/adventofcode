use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input").unwrap();
    let mut res1 = 0;
    let mut connection: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();
        if !connection.contains_key(from) {
            connection.insert(from, Vec::new());
        }
        let v = connection.get_mut(from).unwrap();
        (*v).push(to);
    }
    println!("{res1}");
}
