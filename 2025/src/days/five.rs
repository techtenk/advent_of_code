use std::{collections::HashSet, ops::RangeInclusive};

use crate::Part;

pub fn solve(test: bool, part: Part) -> String {
    let input = include_str!("../inputs/day5.txt");
    let test_input = include_str!("../inputs/day5_test.txt");

    let puzzle = if test { test_input } else { input };

    let ranges_iter = puzzle.lines().filter_map(|line| {
        let parts: Vec<&str> = line.split('-').collect();
        let start: i64 = parts[0].parse().unwrap_or_else(|_| -1);
        if parts.len() < 2 {
            return None;
        }
        let end: i64 = parts[1].parse().unwrap_or_else(|_| 0);
        Some((start, end))
    });

    let ranges = ranges_iter.map(|(start, end)| start..=end).collect::<Vec<RangeInclusive<i64>>>();


    let mut ingredients = Vec::new();
    for line in puzzle.lines() {
        if line.contains("-") || line.trim().is_empty() {
            continue;
        }
        ingredients.push(line.parse::<i64>().unwrap());
    }

    if part == Part::ONE {
        // count how many ingredients fall within any of the ranges -> those are fresh
        let mut fresh_count = 0;
        for ingredient in ingredients {
            for range in &ranges {
                if range.contains(&ingredient) {
                    // println!("Ingredient {} is fresh (in range {:?})", ingredient, range);
                    fresh_count += 1;
                    break;
                }
            }
        }
        return fresh_count.to_string()
    }

    // part two: get the total number of ids in the ranges
    let mut total_count: i64 = 0;

    // sort and merge the ranges
    let mut sorted_ranges = ranges;
    sorted_ranges.sort_by_key(|r| *r.start());
    let mut merged_ranges: Vec<RangeInclusive<i64>> = Vec::new();
    for range in sorted_ranges {
        if let Some(last) = merged_ranges.last_mut() {
            if *last.end() >= *range.start() - 1 {
                // merge
                let new_end = (*last.end()).max(*range.end());
                *last = *last.start()..=new_end;
                continue;
            }
        }
        merged_ranges.push(range);
    }

    // now count the total number of ids in the merged ranges
    for range in merged_ranges {
        total_count += range.end() - range.start() + 1;
    }   


    total_count.to_string()
}