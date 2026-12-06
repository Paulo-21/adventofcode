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
    //ROYGBV
    for c in input.trim().chars() {
        let idx = get_idx(c);
        if counts[idx] == 0 {
            counts[idx] += 1;
        } else if counts[idx] == 1 {
            counts[idx] += 5;
        } else {
            counts[idx] += 6;
        }
    }
    res += counts.iter().sum::<usize>();
    //println!("{:?}", counts);
    if counts[0] > 0 {
        res += 6;
    } else if counts[5] > 0 {
        res += 5;
    } else if counts[4] > 0 {
        res += 4;
    } else if counts[3] > 0 {
        res += 3;
    } else if counts[2] > 0 {
        res += 2;
    } else if counts[1] > 0 {
        res += 1;
    }
    //ROYGBVR
    //res += counts[0] * 6;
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
    let mut final_str = String::new();
    for _ in 0..(counts[0] / 6) + 1 {
        //print!("r");
        final_str.push('r');
    }
    for (idx, &n) in counts[1..].iter().rev().enumerate() {
        let mut letter = 'r';
        if idx == 0 {
            letter = 'v';
        }
        if idx == 1 {
            letter = 'b';
        }
        if idx == 2 {
            letter = 'g';
        }
        if idx == 3 {
            letter = 'y';
        }
        if idx == 4 {
            letter = 'o';
        }
        if n == 0 {
            continue;
        }
        for _ in 0..(n / 6) + 1 {
            //print!("{letter}");
            final_str.push(letter);
        }
    }
    //println!();
    //println!("{final_str}");
    // J'ai eu la flemme de continuer ducoup j'ai filer ca à la partie 1.
    p1(&final_str);
    //println!("{res}");
}
fn main() {
    let input = read_to_string("input.txt").unwrap();
    //let input = read_to_string("exemple1.txt").unwrap();
    p1(&input);
    p2(&input);
}
