use std::{collections::HashSet, fs::read_to_string, hash::Hash};
mod parser;
mod utils;
use utils::*;

use crate::parser::parse_input;
fn rec(current_n: u64, all_op: &[Box<dyn Operation>], cache: &mut HashSet<u64>, depth: u64) {
    if cache.get(&current_n).is_none() {
        cache.insert(current_n);
    }
    if depth == 0 {
        //println!("{current_n}");
        //println!();
        return;
    }
    for op in all_op {
        //print!("depth {}, {} : {} ", depth, op.type_name(), current_n);
        let new_number = op.apply(current_n);
        rec(new_number, all_op, cache, depth - 1);
    }
}
fn rec_p2(
    current_n: u64,
    all_op: &[Box<dyn Operation>],
    cache: &mut HashSet<u64>,
    cache_anti_infini: &mut HashSet<(String, u64)>,
    depth: u64,
) {
    //println!("Depth {depth}");

    if cache.get(&current_n).is_none() {
        if current_n < 10000 {
            cache.insert(current_n);
        }
    }

    for op in all_op {
        //print!("depth {}, {} : {} ", op.type_name(), current_n);
        let new_number = op.apply(current_n);
        if !cache.contains(&new_number) {
            if new_number > 10000 {
                continue;
            }
            //println!("{current_n}, {}", cache_anti_infini.len());
            cache_anti_infini.insert((String::new(), current_n));
            rec_p2(new_number, &all_op, cache, cache_anti_infini, depth + 1);
        }
        //rec_p2(new_number, all_op, cache, depth);
    }
}

fn p1(input: &String) {
    //println!("{}", input);
    let all_op: Vec<Box<dyn Operation>> = parse_input(input);
    let mut cache: HashSet<u64> = HashSet::new();
    for op in &all_op {
        //println!("NEW : ");
        //println!("{}  ", op.type_name());
        let new_number = op.apply(0);
        rec(new_number, &all_op, &mut cache, 2);
    }
    //println!("{:?}", cache);
    println!("RES : {}", cache.iter().sum::<u64>());
}
fn p2(input: &String) {
    let all_op: Vec<Box<dyn Operation>> = parse_input(input);
    let mut cache: HashSet<u64> = HashSet::new();
    let mut cache_anti_infini: HashSet<(String, u64)> = HashSet::new();
    for op in &all_op {
        //println!("NEW : ");
        //println!("{}  ", op.type_name());
        let new_number = op.apply(0);
        if cache_anti_infini
            .get(&(op.type_name().to_string(), 0))
            .is_none()
        {
            cache_anti_infini.insert((op.type_name().to_string(), 0));
            rec_p2(new_number, &all_op, &mut cache, &mut cache_anti_infini, 0);
        }
    }
    //println!("{:?}", cache);
    println!("RES   : {}", cache.iter().sum::<u64>());
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    //let input = read_to_string("exemple.txt").unwrap();
    p1(&input);
    p2(&input);

    //println!("EXACT : 35332647");
}
//21313 TO Low
//822445 LOW
