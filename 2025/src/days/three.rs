use crate::utils::Part;


pub fn solve(test: bool, part: Part) -> String {


    let input = include_str!("../inputs/day3.txt");
    let test_input = include_str!("../inputs/day3_test.txt");

    let puzzle = if test { test_input } else { input };

    let batteries_to_chose = match part { Part::ONE => 2, Part::TWO => 12 };

    let mut max_joltage = 0;

    for line in puzzle.lines() {

        let mut batteries = Vec::new();
        let mut remaining_string = line.to_string();
        for i in 1..=batteries_to_chose {
            let (next_digit, rs) = get_next_digit(remaining_string, batteries_to_chose - i);
            batteries.push(next_digit);
            remaining_string = rs;
        }
        let joltage_str: String = batteries.iter().collect();
        let joltage: i128 = joltage_str.parse().unwrap();
        // println!("joltage: {}", joltage);
        max_joltage += joltage;
    }

    max_joltage.to_string()
}

fn get_next_digit(digits: String, reserve_space: usize) -> (char, String) {
    let digit = digits.chars().collect::<Vec<char>>()[0..digits.len()-reserve_space].iter().fold('0', |x, next| {if *next > x { return *next; } return x;});
    let digit_pos = digits.find(digit).unwrap();
    let remaining_string = digits.chars().skip(digit_pos + 1).collect::<String>();
    (digit, remaining_string)
}