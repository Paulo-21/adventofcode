use crate::utils::*;

pub fn parse_input(input: &String) -> Vec<Box<dyn Operation>> {
    let spl = input.split_ascii_whitespace();
    let mut operations: Vec<Box<dyn Operation>> = Vec::new();

    for el in spl {
        let mut r = el.chars();
        r.next();
        let one = r.next();
        match one {
            Some('*') => {
                let mut part1 = String::new();
                while let Some(c1) = r.next() {
                    if c1 == ']' {
                        break;
                    }
                    part1.push(c1);
                }
                //println!("{}", part1);
                operations.push(Box::new(Multiply {
                    to_mul: part1.parse().unwrap(),
                }));
            }
            Some('/') => {
                let mut part1 = String::new();
                while let Some(c1) = r.next() {
                    if c1 == ']' {
                        break;
                    }
                    part1.push(c1);
                }
                operations.push(Box::new(Divide {
                    to_div: part1.parse().unwrap(),
                }));
            }
            Some('o') => {
                operations.push(Box::new(Octale));
            }
            Some('b') => {
                operations.push(Box::new(Bksp));
            }
            _ => {
                let mut part1 = String::from(one.unwrap());
                let mut is_append = true;
                while let Some(c1) = r.next() {
                    if c1 == ']' {
                        break;
                    }
                    if c1 == '-' {
                        r.next();
                        let mut part2 = String::new();
                        while let Some(c2) = r.next() {
                            if c2 == ']' {
                                break;
                            }
                            part2.push(c2);
                        }
                        operations.push(Box::new(ReplaceOcc {
                            bad: part1.parse().unwrap(),
                            good: part2.parse().unwrap(),
                        }));
                        is_append = false;
                        break;
                    }
                    part1.push(c1);
                }
                if is_append {
                    operations.push(Box::new(Append {
                        to_add: part1.parse().unwrap(),
                    }));
                }
            }
        }
    }
    //println!("{:?}", operations);
    operations
}
