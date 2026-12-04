use std::io::{BufRead, BufReader};
use std::fs::File;

const PATTERN_FOR_ROBOT: &str = "roygbv";

const INPUT_FILENAME: &str = "src/day_2_input.txt";


pub fn solution() {
    let file = File::open(INPUT_FILENAME).expect("Can't open a file");
    let reader = BufReader::new(file);

    let program: String = reader.lines().next().unwrap().unwrap();

    println!("{}", program)
}

