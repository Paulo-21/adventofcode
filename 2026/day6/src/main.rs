use std::{collections::HashMap, fs::read_to_string, mem::swap};
fn p1(input: &String) {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.trim_end().lines() {
        let mut r = line.split('-');
        let vertex: u32 = r.next().unwrap().parse().unwrap();
        let next_numbers = r.next().unwrap();
        let some_neigthbourg: Vec<u32> = next_numbers
            .split(',')
            .map(|s| s.parse().unwrap())
            .collect();
        for el in some_neigthbourg.iter() {
            if let Some(v) = graph.get_mut(el) {
                if !v.contains(&vertex) {
                    v.push(vertex);
                }
            } else {
                graph.insert(*el, Vec::from([vertex]));
            }
        }
        if graph.contains_key(&vertex) {
            let neigtbourg = graph.get_mut(&vertex).unwrap();
            neigtbourg.extend(some_neigthbourg);
        } else {
            graph.insert(vertex, some_neigthbourg);
        }
    }
    let mut r = Vec::new();
    for (k, e) in graph.iter_mut() {
        if e.len() == 2 {
            r.push(*k);
        }
    }
    //println!("{:?}", r);
    let mut round = Vec::new();
    while graph.len() > 1 {
        for v in r.iter() {
            if let Some(n) = graph.remove(v) {
                round.extend(n);
            }
        }

        swap(&mut r, &mut round);
        round.clear();
    }
    println!("{}", graph.keys().next().unwrap())
}
fn p2(input: &String) {}
fn main() {
    let input = read_to_string("input.txt").unwrap();
    p1(&input);
    p2(&input);
}
