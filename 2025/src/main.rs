
mod days;
mod utils;
use std::env::args;

use crate::days::one::*;
use crate::days::two::solve as solve_day2;
use crate::days::three::solve as solve_day3;
use crate::days::four::solve as solve_day4;
use crate::utils::*;

#[derive(Clone, Copy)]
struct Day {
    number: i8,
    solve: fn(bool, Part) -> String
}


fn main() {
    let mut days: Vec<Day> = Vec::new();
    days.push(Day {
        number: 1,
        solve
    });

    days.push(Day {
        number: 2,
        solve: solve_day2,
    });

    days.push(Day {
        number: 3,
        solve: solve_day3,
    });
    
    days.push(Day {
        number: 4,
        solve: solve_day4,
    });

    days.push(Day {
        number: 5,
        solve: days::five::solve,
    });


    let mut puzzles_to_run: Vec<Day> = Vec::new();
    if args().any(|arg| arg.eq("--all")) {
        puzzles_to_run = days.clone();
    } else {
        puzzles_to_run.push(days.pop().unwrap());
    }

    let test = args().any(|arg| arg.eq("--test"));
    for puzzle in puzzles_to_run {
        println!("Day {} part 1: {}", puzzle.number, (puzzle.solve)(test, Part::ONE));
        println!("Day {} part 2: {}", puzzle.number, (puzzle.solve)(test, Part::TWO));
    }

}
