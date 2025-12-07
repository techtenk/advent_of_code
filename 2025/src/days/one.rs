
use crate::utils::*;
enum Direction {
    RIGHT,
    LEFT,
    ERROR,
}

pub fn solve(test: bool, part: Part) -> String {
    let input = include_str!("../inputs/day1.txt");
    let test_input = include_str!("../inputs/day1_test.txt");

    let puzzle = if test { test_input } else { input };

    let mut lock_position = 50;
    let mut zero_count = 0;
    let mut num_of_clicks = 0;
    for line in puzzle.lines() {
        let direction = match line.chars().next() {
            Some('R') => Direction::RIGHT,
            Some('L') => Direction::LEFT,
            _ => Direction::ERROR,
        };

        let mut steps = line.split_at(1).1.parse::<i32>().unwrap();
        
        steps = match direction {
            Direction::LEFT => steps * -1,
            _ => steps,
        };

        // simulate the lock so we can count the clicks
        while steps.abs() >= 100 {
            if steps > 0 {
                num_of_clicks += 1;
                steps -= 100;
            } else {
                num_of_clicks += 1;
                steps += 100;
            }
        }
        if steps > 0 && lock_position != 0 {
            if lock_position + steps >= 100 { num_of_clicks += 1;}
        } else if steps < 0 && lock_position != 0 {
            if lock_position + steps <= 0 { num_of_clicks += 1; }
        }
        // now the final steps
        lock_position += steps;
       
        
        if lock_position > 99 || lock_position < 0 {
            lock_position = lock_position % 100;
            if lock_position < 0 { lock_position += 100;}
            // println!("Rotated: {}, New position: {}", line, lock_position);

        }

        if lock_position == 0 {
            zero_count += 1;
        }
    }

    if part == Part::TWO {
        return num_of_clicks.to_string();
    }
    zero_count.to_string()
}