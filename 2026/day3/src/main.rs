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

fn main() {
    let input = read_to_string("input.txt").unwrap();
    p1(&input);
}
