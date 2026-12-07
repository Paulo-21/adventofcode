use std::fmt::Debug;

pub trait Operation: Debug {
    fn apply(&self, n: u64) -> u64;
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}
#[derive(Debug)]
pub struct Append {
    pub to_add: u64,
}
impl Operation for Append {
    fn apply(&self, n: u64) -> u64 {
        n * 10 + self.to_add
    }
}
#[derive(Debug)]
pub struct Multiply {
    pub to_mul: u64,
}

impl Operation for Multiply {
    fn apply(&self, n: u64) -> u64 {
        n * self.to_mul
    }
}
#[derive(Debug)]
pub struct Divide {
    pub to_div: u64,
}
impl Operation for Divide {
    fn apply(&self, n: u64) -> u64 {
        n / self.to_div
    }
}
#[derive(Debug)]
pub struct ReplaceOcc {
    pub bad: u64,
    pub good: u64,
}
impl Operation for ReplaceOcc {
    fn apply(&self, mut n: u64) -> u64 {
        if n == 0 {
            return if self.bad == 0 { self.good } else { 0 };
        }
        let mut new = 0;
        let mut multiplier = 1;
        while n > 0 {
            let check = n % 10;
            n /= 10;
            if check == self.bad {
                new += self.good * multiplier;
            } else {
                new += check * multiplier;
            }
            multiplier *= 10;
        }
        new
    }
}
#[derive(Debug)]
pub struct Octale;
impl Operation for Octale {
    fn apply(&self, mut n: u64) -> u64 {
        let mut new = 0;
        let mut multiplier = 1;
        while n > 0 {
            new += (7 & n) * multiplier;
            n = n >> 3;
            multiplier *= 10;
        }
        return new;
    }
}
#[derive(Debug)]
pub struct Bksp;
impl Operation for Bksp {
    fn apply(&self, n: u64) -> u64 {
        n / 10
    }
}
