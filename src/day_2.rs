use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::fs::File;

const PATTERN_FOR_ROBOT: &str = "roygbv";

const INPUT_FILENAME: &str = "src/day_2_input.txt";


pub fn solution() {
    let file = File::open(INPUT_FILENAME).expect("Can't open a file");
    let reader = BufReader::new(file);

    let program: String = reader.lines().next().unwrap().unwrap();

    println!("{}", program);

    let mut wp_distance_matrix: HashMap<(char, char), usize> = HashMap::new();

    
    for (letter_index, letter) in PATTERN_FOR_ROBOT.chars().enumerate() {
        for (other_letter_index, other_letter) in PATTERN_FOR_ROBOT.chars().enumerate() {
            let distance: usize;
            if letter_index < other_letter_index {
                distance =  other_letter_index - letter_index;
            } else if letter_index == other_letter_index {
                distance = PATTERN_FOR_ROBOT.len();
            } else {
                distance = PATTERN_FOR_ROBOT.len() - letter_index + other_letter_index;
            }
            wp_distance_matrix.insert((letter, other_letter), distance);
        }
    }
    
    let mut sum_distance = 0;
    let mut first_letter = PATTERN_FOR_ROBOT.chars().next().unwrap();
    for program_letter in program.chars() {
        let distance = wp_distance_matrix.get(&(first_letter, program_letter)).unwrap();
        sum_distance += distance;
        first_letter = program_letter;
    }

    println!("The total distance is: {}", sum_distance);

    let mut rearranged_program: Vec<char> = program.chars().collect();

    rearranged_program.sort_by_key(|&letter| std::cmp::Reverse(wp_distance_matrix.get(&(PATTERN_FOR_ROBOT.chars().next().unwrap(), letter)).unwrap()));
    
    println!("The rearranged program is: {}", rearranged_program.iter().collect::<String>());
    
    let mut rear_sum_distance = 0;
    let mut rear_first_letter = PATTERN_FOR_ROBOT.chars().next().unwrap();
    for program_letter in rearranged_program {
        let distance = wp_distance_matrix.get(&(rear_first_letter, program_letter)).unwrap();
        rear_sum_distance += distance;
        rear_first_letter = program_letter;
    }

    println!("The total distance for rearranged program is: {}", rear_sum_distance);



}

