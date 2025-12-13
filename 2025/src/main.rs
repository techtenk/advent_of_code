
mod days;
mod utils;
use crate::days::one::*;
use crate::days::two::solve as solve_day2;
use crate::days::three::solve as solve_day3;
use crate::utils::*;


fn main() {
    // let solution1 = solve(false, Part::ONE);
    // println!("Day 1 - part 1: {}", solution1);

    // let solution2 = solve(false, Part::TWO);
    // println!("Day 1 - part 2: {}", solution2);

    // println!("Day 2 - part 1: {}", solve_day2(false, Part::ONE));

    // println!("Day 2 - part 2: {}", solve_day2(false, Part::TWO));

    println!("Day 3 - part 2: {}", solve_day3(false, Part::ONE));
    println!("Day 3 - part 2: {}", solve_day3(false, Part::TWO));
}
