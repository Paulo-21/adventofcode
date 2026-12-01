use ndarray::prelude::*;
use ndarray_linalg::Solve;

fn main() {
    let a: Array2<f64> = array![[3., 2., -1.], [2., -2., 4.], [-2., 1., -2.]];
    let b: Array1<f64> = array![1., -2., 0.];
    let x = a.solve_into(b).unwrap();
    println!("{:?}", x);
}
