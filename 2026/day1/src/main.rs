use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let input = read_to_string("input.txt").unwrap();
    //let input = read_to_string("exemple.txt").unwrap();
    let mut occurancy = HashMap::new();
    for line in input.lines() {
        let n: u64 = line.parse().unwrap();
        occurancy
            .entry(n)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
        println!("K : {}, v : {}", n, occurancy.get(&n).unwrap());
    }
    let mut v = [0, 0, 0];
    let mut vo = [u32::MAX, u32::MAX, u32::MAX];
    for (key, counter) in occurancy {
        for (idx, value) in vo.iter_mut().enumerate() {
            if counter < *value {
                match idx {
                    0 => {
                        v[2] = v[1];
                        v[1] = v[0];
                    }
                    1 => {
                        v[2] = v[1];
                    }
                    _ => {}
                }
                *value = counter;
                v[idx] = key;
                break;
            }
        }
    }
    let mut res = 1;
    for i in v {
        res *= i;
    }
    println!("{res}");
}
