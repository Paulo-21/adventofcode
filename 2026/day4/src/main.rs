use std::fs::read_to_string;
fn process(ss: &str) -> usize {
    let barcode = ss.trim().chars().collect::<Vec<_>>();

    if barcode.iter().filter(|&x| *x != '?').count() <= 1 {
        return 1;
    }

    for n in 1..=barcode.len() {
        let mut code = vec!['?'; n];
        let mut i_instr = 0;
        let mut i_barcode = 0;
        let mut work = true;
        while i_barcode < barcode.len() {
            if barcode[i_barcode] != '?' && code[i_instr] == '?' {
                code[i_instr] = barcode[i_barcode];
            } else if barcode[i_barcode] != '?'
                && code[i_instr] != '?'
                && code[i_instr] != barcode[i_barcode]
            {
                work = false;
                break;
            }

            i_barcode += 1;
            i_instr += 1;
            i_instr = i_instr % code.len();
        }
        if work {
            //println!("code : {:?}", code);
            return n;
        }
    }
    barcode.len()
}
fn p1(input: &String) {
    let mut res = 0;
    for line in input.trim_end().lines() {
        //print!("{line} : ");
        let l = process(line);
        //println!("{}", l);
        res += l;
    }
    println!("{res}");
}
fn p2(input: &String) {
    let new_input = input.replace(['\r', '\n'], "");
    p1(&new_input);
}
fn main() {
    let input = read_to_string("input.txt").unwrap();
    //let input = read_to_string("exemple.txt").unwrap();
    p1(&input);
    p2(&input);
}
//8491 HIGHT
