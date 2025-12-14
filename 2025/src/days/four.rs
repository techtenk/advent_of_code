use std::collections::HashSet;

use crate::utils::Part;


pub fn solve(test: bool, part: Part) -> String {
    let input = include_str!("../inputs/day4.txt");
    let test_input = include_str!("../inputs/day4_test.txt");

    let puzzle = if test { test_input } else { input };

    let square_dimension = puzzle.lines().next().unwrap().len() + 2;

    let blank_row = vec!['.'; square_dimension];
    let mut puzzle_with_buffer: Vec<char> = blank_row.clone();
    for line in puzzle.lines() {
        puzzle_with_buffer.push('.');
        puzzle_with_buffer.append(&mut line.chars().collect::<Vec<char>>());
        puzzle_with_buffer.push('.');
    }
    puzzle_with_buffer.extend(blank_row.iter());


    let mut accessible_paper_count = 0;
    let mut previous_accessible_paper_count = -1;
    let mut accessible_paper: HashSet<(usize, usize)> = HashSet::new();
    while accessible_paper_count > previous_accessible_paper_count {
        previous_accessible_paper_count = accessible_paper_count;
        for i in 1..square_dimension-1 {
            // each row
            for j in 1..square_dimension-1 {
                if !puzzle_with_buffer[i*square_dimension + j].eq(&'@') {
                    continue;
                }
                // each column
                let mut adjacents: Vec<char> = Vec::new();
                // top left
                if !accessible_paper.contains(&(i-1, j-1)) {
                    adjacents.push(puzzle_with_buffer[(i-1) * square_dimension + j-1]);
                }
                
                // top middle
                if !accessible_paper.contains(&(i-1, j)) {
                    adjacents.push(puzzle_with_buffer[(i-1) * square_dimension + j]);
                }
                
                // top right
                if !accessible_paper.contains(&(i-1, j+1)) {
                    adjacents.push(puzzle_with_buffer[(i-1) * square_dimension + j+1]);
                }

                // middle left
                if !accessible_paper.contains(&(i, j-1)) {
                    adjacents.push(puzzle_with_buffer[i * square_dimension + j - 1]);
                }
                // middle right
                if !accessible_paper.contains(&(i, j+1)) {
                    adjacents.push(puzzle_with_buffer[i * square_dimension + j + 1]);
                }

                // bottom left
                if !accessible_paper.contains(&(i+1, j-1)) {
                    adjacents.push(puzzle_with_buffer[(i+1) * square_dimension + j-1]);
                }
                // bottom middle
                if !accessible_paper.contains(&(i+1, j)) {
                    adjacents.push(puzzle_with_buffer[(i+1) * square_dimension + j]);
                }
                // bottom right
                if !accessible_paper.contains(&(i+1, j+1)) {
                    adjacents.push(puzzle_with_buffer[(i+1) * square_dimension + j+1]);
                }

                let count = adjacents.iter().fold(0, |carry, spot| if spot.eq(&'@') { 
                        return carry + 1;
                    } else {
                        carry 
                    });
                if count < 4 {
                    // println!("accessible paper at ({}, {})", i, j);
                    if part == Part::TWO {
                        let new = accessible_paper.insert((i,j));
                        accessible_paper_count += match new { true => 1,  _ => 0};
                    } else {
                        accessible_paper_count += 1;
                    }
                    
                }
            }
        }
        if part == Part::ONE { break; }
    }
    

    accessible_paper_count.to_string()
}