// ---------------------------------------------------
//  Advent of Code 2026
//  Day 1: Dusty Shed
//
//  Copyright © 2026 Michael Fenske. See LICENSE.txt.
// ---------------------------------------------------

use std::collections::HashMap;

const INPUT: &str = include_str!("day01.in");

pub fn run() {
    let ids: Vec<usize> = INPUT.lines().map(|n| n.parse().unwrap_or_default()).collect();
    let (result_one, result_two) = puzzle_one_two(&ids);

    println!("Result for puzzle 1: {result_one}",);
    println!("Result for puzzle 2: {result_two}");
}


// --------------
//  Puzzle 1 + 2
// --------------

fn puzzle_one_two(ids: &[usize]) -> (usize, usize) {
    let mut id_counts: HashMap<&usize, usize> = HashMap::new();

    for id in ids {
        *id_counts.entry(id).or_default() += 1;
    }

    let mut counts: Vec<_> = id_counts.into_iter().collect();

    counts.sort_unstable_by_key(|n| std::cmp::Reverse(n.1));

    (
        counts.iter().take(3).map(|(k, _)| *k).product(),
        counts.iter().skip(counts.len() - 3).map(|(k, _)| *k).product(),
    )
}
