use std::{collections::HashMap};

use crate::utils::*;

pub fn solve(test: bool, part: Part) -> String {
    let input = include_str!("../inputs/day2.txt");
    let test_input = include_str!("../inputs/day2_test.txt");

    let puzzle = if test { test_input } else { input };

    let mut invalid: i64 = 0;
    for range in puzzle.split(',') {
        // parse the range into it's start and end
        let (start, end)  = range.split('-').fold((-1, -1), 
            |mut acc, val| if acc.0 == -1 { acc.0 = val.parse::<i64>().unwrap(); acc } else { acc.1 = val.parse::<i64>().unwrap(); acc }
        );

        // step through the range doing validity checks
        for i in start..=end {
            if part == Part::ONE {
                if invalid_for_doubles(i) {
                    invalid += i;
                }
            } else {
                if invalid_for_repeats(i) {
                    invalid += i;
                }
            }
            
        }

    }

    invalid.to_string()
}

fn invalid_for_doubles(val: i64) -> bool {
    // convert to string
    let val_str = val.to_string();
    // if it's an odd number of digits it can't be a double
    if val_str.len() % 2 == 1 { return false; }

    // now split at half and check if both sides match
    let char_vec = val_str.chars().collect::<Vec<char>>();
    let (first, second) = char_vec.split_at(char_vec.len() / 2);
    if first == second {
        return true; // invalid because it's doubles
    }
    false
}

fn invalid_for_repeats(val: i64) -> bool {
    // convert to string
    let val_str = val.to_string();

    // create a map of integer -> String for each length of pattern
    let mut patterns: HashMap<usize, &str> = HashMap::new();

    for length in 1..=val_str.len() / 2 {
        patterns.insert(length, val_str.get(0..length).unwrap());
    }

    // now for each pattern, construct the repeated pattern until it matches the total length and compare
    // if any match, then the string is invalid
    for (_, p) in patterns.iter() {
        let mut test_string = format!("{}{}", *p, *p);
        while test_string.len() < val_str.len() {
            // add another
            test_string = format!("{}{}", test_string, *p);
        }

        // now see if it's the right length
        if test_string.len() == val_str.len() {
            
            // now see if they match
            if test_string.eq(&val_str) { 
                // println!("Testing if {} equals {}", test_string, val_str);
                return true;
            }
        }
    }
    false
}
