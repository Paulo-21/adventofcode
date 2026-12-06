use std::fs::read_to_string;

fn p1(input: &String) {
    let mut res = 0;
    let mut map = Vec::new();
    for line in input.trim_end().lines() {
        let r: Vec<char> = line.chars().collect();
        map.push(r);
    }
    for (y, line) in map.iter().enumerate() {
        for (x, &c) in line.iter().enumerate() {
            if c != '#' {
                continue;
            }
            for (idx_scan, &f) in line[(x + 1)..].iter().enumerate() {
                if f != '#' {
                    continue;
                }
                let newx1 = x;
                let newy1 = y + idx_scan + 1;
                let newx2 = x + idx_scan + 1;
                let newy2 = newy1;
                if newx2 < map[0].len()
                    && newy1 < map.len()
                    && map[newy1][newx1] == '#'
                    && map[newy2][newx2] == '#'
                {
                    res += 1;
                }
            }
        }
    }
    println!("{res}");
}
fn p2(input: &String) {
    let mut res = 0;
    let mut map = Vec::new();
    for line in input.trim_end().lines() {
        let r: Vec<char> = line.chars().collect();
        map.push(r);
    }
    for (y, line) in map.iter().enumerate() {
        for (x, &c) in line.iter().enumerate() {
            if c != '#' {
                continue;
            }
            //Scanning part
            let maxlength = (map[0].len() - x).min(map.len() - y);
            //println!("coord : {y}{x}");
            for ynew in y + 1..y + 1 + maxlength {
                //println!("y : {ynew}");
                if map.len() <= ynew {
                    break;
                }
                //println!("{:?}", map[ynew]);
                for xnew in 0..=x {
                    if map[ynew][xnew] != '#' {
                        continue;
                    }
                    //println!("coord scann : {ynew}{xnew}");

                    let godown = match ynew.checked_sub(y) {
                        Some(v) => v,
                        None => continue,
                    };
                    let goleft = match x.checked_sub(xnew) {
                        Some(v) => v,
                        None => continue,
                    };

                    let y3new = ynew + goleft;
                    let x3new = xnew + godown;
                    let y4new = y3new - godown;
                    let x4new = x3new + goleft;
                    //println!("coord scann : {y3new}{x3new}");
                    //println!("coord scann : {y4new}{x4new}");

                    if y3new < map.len()
                        && x3new < map[0].len()
                        && map[y3new][x3new] == '#'
                        && y4new < map.len()
                        && x4new < map[0].len()
                        && map[y4new][x4new] == '#'
                    {
                        res += 1;
                    }
                }
            }
        }
    }
    println!("{res}");
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    //let input = read_to_string("exemple.txt").unwrap();
    p1(&input);
    p2(&input);
}
