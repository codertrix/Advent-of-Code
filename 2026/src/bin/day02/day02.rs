// ---------------------------------------------------
//  Advent of Code 2026
//  Day 2: Fulminating Farmland
//
//  Copyright © 2026 Michael Fenske. See LICENSE.txt.
// ---------------------------------------------------

const INPUT: &str = include_str!("day02.in");
const PATTERN_LEN: usize = 6;

pub fn run() {
    let (result_one, result_two) = puzzle_one_two();

    println!("Result for puzzle 1: {result_one}");
    println!("Result for puzzle 2: {result_two}");
}


// --------------
//  Puzzle 1 + 2
// --------------

fn puzzle_one_two() -> (usize, usize) {
    let mut idx = 0;
    let mut distance_one = 0;
    let mut counts = [0; PATTERN_LEN];

    for c in INPUT.trim().chars() {
        let mut next_idx = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("wrong input"),
        };

        counts[next_idx] += 1;

        if next_idx <= idx {
            next_idx += PATTERN_LEN;
        }

        distance_one += next_idx - idx;
        idx = next_idx % PATTERN_LEN;
    }

    let mut distance_two = counts[0] * PATTERN_LEN;
    let mut delta = if distance_two == 0 { 0 } else { 1 };

    for &count in counts[1..].iter().rev() {
        if count == 0 {
            delta += 1;
        } else {
            distance_two += count * PATTERN_LEN - delta;
            delta = 1;
        }
    }

    (distance_one, distance_two)
}
