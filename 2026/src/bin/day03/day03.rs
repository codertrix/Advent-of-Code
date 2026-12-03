// ---------------------------------------------------
//  Advent of Code 2026
//  Day 3: Foggy Forest
//
//  Copyright © 2026 Michael Fenske. See LICENSE.txt.
// ---------------------------------------------------

const INPUT: &str = include_str!("day03.in");

pub fn run() {
    let grid: Vec<_> = INPUT.lines().map(|line| line.chars().collect()).collect();
    let (result_one, result_two) = puzzle_one_two(&grid);

    println!("Result for puzzle 1: {result_one}");
    println!("Result for puzzle 2: {result_two}");
}


// --------------
//  Puzzle 1 + 2
// --------------

fn puzzle_one_two(grid: &[Vec<char>]) -> (usize, usize) {
    let mut square_count_one = 0;
    let mut square_count_two = 0;
    let columns = grid[0].len();
    let lines = grid.len();

    for line in 0..lines - 1 {
        for column in 0..columns - 1 {
            if grid[line][column] == '.' {
                continue;
            }

            for dl in 0..lines - line {
                for dc in 1..columns - column {
                    let mut l = line + dl;
                    let mut c = column + dc;

                    if l >= lines || c >= columns || grid[l][c] == '.' {
                        continue;
                    }

                    l += dc;

                    if dl > c {
                        continue;
                    }

                    c -= dl;

                    if l >= lines || c >= columns || grid[l][c] == '.' {
                        continue;
                    }

                    if dl > l || dc > c {
                        continue;
                    }

                    l -= dl;
                    c -= dc;

                    if l >= lines || c >= columns || grid[l][c] == '.' {
                        continue;
                    }

                    square_count_two += 1;

                    if dl == 0 {
                        square_count_one += 1;
                    }
                }
            }
        }
    }

    (square_count_one, square_count_two)
}
