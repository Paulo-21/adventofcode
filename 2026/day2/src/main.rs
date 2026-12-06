use std::fs::read_to_string;
const fn get_idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 6,
    }
}

const MATRICE: [[usize; 6]; 6] = {
    let mut mat = [[0; 6]; 6];
    let mut i = 0;
    while i < 6 {
        let mut k = 0;
        while k < 6 {
            if i >= k {
                mat[i][k] = 6 - (i - k);
            } else {
                mat[i][k] = (k as isize - i as isize).abs() as usize;
            }
            k += 1;
        }
        i += 1;
    }
    mat
};
fn p1(input: &String) {
    let mut res = 0;
    let mut from = 0;
    let mut to = 0;

    for c in input.trim().chars() {
        //println!("{c}");
        from = to;
        to = get_idx(c);
        res += MATRICE[from][to];
    }
    println!("{res}");
}
fn p2(input: &String) {
    let mut res: usize = 0;
    let mut counts = [0; 6];

    for c in input.trim().chars() {
        println!("eee{}!!!", c);
        let idx = get_idx(c);
        if counts[idx] == 0 {
            counts[idx] += 1;
        } else {
            counts[idx] += 6;
        }
        /*match c {
            'r' => {
                if counts[0] == 0 {
                    counts[0] += 1
                } else {
                    counts[0] *= 6
                }
            }
            'o' => counts[1] += 1,
            'y' => counts[2] += 1,
            'g' => counts[3] += 1,
            'b' => counts[4] += 1,
            'v' => counts[5] += 1,
            _ => {}
        }*/
    }
    //res += counts[0] * 6;
    res += counts.iter().sum::<usize>();
    let mut last = 0;
    for (i, n) in counts[1..].iter().rev().enumerate() {
        if *n != 0 {
            let from = last;
            let to = 5 - i;
            res += MATRICE[from][to];
            last = to;
            res -= 1;
        }
    }
    println!("{res}");
}
fn main() {
    //let input = read_to_string("input.txt").unwrap();
    let input = read_to_string("exemple1.txt").unwrap();
    //p1(&input);
    p2(&input);
}
