// ---------------------------------------------------
//  Advent of Code 2025
//  Day 8: Playground
//
//  Copyright © 2025 Michael Fenske. See LICENSE.txt.
// ---------------------------------------------------

const INPUT: &str = include_str!("day08.in");

pub fn run() {
    let boxes: Vec<_> = INPUT
        .lines()
        .map(|line| {
            let parts: Vec<i64> = line.split(',').map(|n| n.parse().unwrap()).collect();
            (parts[0], parts[1], parts[2])
        })
        .collect();
    let (result_one, result_two) = puzzle_one_two(boxes);

    println!("Result for puzzle 1: {}", result_one);
    println!("Result for puzzle 2: {}", result_two);
}


// --------------
//  Puzzle 1 + 2
// --------------

fn puzzle_one_two(boxes: Vec<(i64, i64, i64)>) -> (usize, i64) {
    let mut distances = Vec::new();
    let mut parents = Parents::new();
    let mut sizes = vec![0; boxes.len()];

    for idx1 in 0..boxes.len() {
        parents.parents.push(idx1);

        for idx2 in (idx1 + 1)..boxes.len() {
            distances.push((distance(boxes[idx1], boxes[idx2]), idx1, idx2));
        }
    }

    distances.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let dist_iter = distances.iter();

    // Puzzle 1
    for (_, a, b) in dist_iter.take(1000) {
        parents.connect(*a, *b);
    }

    for jb in 0..boxes.len() {
        sizes[parents.root(jb)] += 1;
    }

    sizes.sort_unstable_by(|a, b| b.cmp(a));

    let result_one = sizes.iter().take(3).product();
    let mut result_two = 0;
    let mut circuits: usize = sizes.iter().map(|size| if *size > 0 { 1 } else { 0 }).sum();

    // Puzzle 2
    for (_, a, b) in distances {
        if parents.root(a) == parents.root(b) {
            continue;
        }

        parents.connect(a, b);
        circuits -= 1;

        if circuits == 1 {
            result_two = boxes[a].0 * boxes[b].0;
            break;
        }
    }

    (result_one, result_two)
}

struct Parents {
    parents: Vec<usize>,
}

impl Parents {
    fn new() -> Self {
        Parents { parents: Vec::new() }
    }

    fn root(&mut self, idx: usize) -> usize {
        if self.parents[idx] == idx {
            idx
        } else {
            self.parents[idx] = self.root(self.parents[idx]);
            self.parents[idx]
        }
    }

    fn connect(&mut self, a: usize, b: usize) {
        let root_a = self.root(a);
        self.parents[root_a] = self.root(b);
    }
}

fn distance(a: (i64, i64, i64), b: (i64, i64, i64)) -> i64 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    let dz = a.2 - b.2;

    (dx * dx + dy * dy + dz * dz).isqrt()
}
