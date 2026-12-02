// ---------------------------------------------------
//  Advent of Code 2026
//  Day 2: Fulminating Farmland
//
//  Copyright © 2026 Michael Fenske. See LICENSE.txt.
// ---------------------------------------------------

mod day02;

fn main() {
    let start_time = std::time::SystemTime::now();

    println!("\n-----------------------------");
    println!(" Day 2: Fulminating Farmland");
    println!("-----------------------------");

    day02::run();

    let end_time = std::time::SystemTime::now();
    println!("{:?}", end_time.duration_since(start_time).unwrap());
}
