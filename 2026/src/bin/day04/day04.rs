// ---------------------------------------------------
//  Advent of Code 2026
//  Day 4: Perilous Pier
//
//  Copyright © 2026 Michael Fenske. See LICENSE.txt.
// ---------------------------------------------------

const INPUT: &str = include_str!("day04.in");

pub fn run() {
    println!("Result for puzzle 1: {}", puzzle_one_two(INPUT));
    println!(
        "Result for puzzle 2: {}",
        puzzle_one_two(&INPUT.lines().collect::<Vec<&str>>().join(""))
    );
}


// --------------
//  Puzzle 1 + 2
// --------------

fn puzzle_one_two(codes: &str) -> usize {
    let mut instruction_count = 0;

    for code in codes.lines() {
        for part_len in 1..=code.len() {
            let mut part: Vec<_> = code[..part_len].chars().collect();
            let mut is_valid = true;

            for (idx, c) in code.chars().enumerate() {
                let instruction = part[idx % part_len];

                if c == '?' || c == instruction {
                    continue;
                }

                if instruction == '?' {
                    part[idx % part_len] = c;
                } else {
                    is_valid = false;
                    break;
                }
            }

            if is_valid {
                instruction_count += part_len;
                break;
            }
        }
    }

    instruction_count
}
