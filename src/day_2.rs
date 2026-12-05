use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::fs::File;

const PATTERN_FOR_ROBOT: &str = "roygbv";

const INPUT_FILENAME: &str = "src/day_2_input.txt";

fn create_distance_matrix(pattern: &str) -> HashMap<(char, char), usize> {
    let mut wp_distance_matrix: HashMap<(char, char), usize> = HashMap::new();
    
    for (letter_index, letter) in pattern.chars().enumerate() {
        for (other_letter_index, other_letter) in pattern.chars().enumerate() {
            let distance: usize;
            if letter_index < other_letter_index {
                distance =  other_letter_index - letter_index;
            } else if letter_index == other_letter_index {
                distance = pattern.len();
            } else {
                distance = pattern.len() - letter_index + other_letter_index;
            }
            wp_distance_matrix.insert((letter, other_letter), distance);
        }
    }
    return wp_distance_matrix;
}

fn calculate_distance(program: &str, pattern: &str, wp_distance_matrix: &HashMap<(char, char), usize>) -> usize {
    let mut sum_distance = 0;
    let mut first_letter = pattern.chars().next().unwrap();
    for program_letter in program.chars() {
        let distance = wp_distance_matrix.get(&(first_letter, program_letter)).unwrap();
        sum_distance += distance;
        first_letter = program_letter;
    }
    return sum_distance;
}

pub fn solution() {
    let file = File::open(INPUT_FILENAME).expect("Can't open a file");
    let reader = BufReader::new(file);

    let program: String = reader.lines().next().unwrap().unwrap();

    let wp_distance_matrix: HashMap<(char, char), usize> = create_distance_matrix(PATTERN_FOR_ROBOT);

    let sum_distance = calculate_distance(&program, PATTERN_FOR_ROBOT, &wp_distance_matrix);

    println!("The total distance is: {}", sum_distance);

    let mut rearranged_program: Vec<char> = program.chars().collect();

    rearranged_program.sort_by_key(|&letter| std::cmp::Reverse(wp_distance_matrix.get(&(PATTERN_FOR_ROBOT.chars().next().unwrap(), letter)).unwrap()));
    
    let rear_sum_distance = calculate_distance(&rearranged_program.iter().collect::<String>(), PATTERN_FOR_ROBOT, &wp_distance_matrix);

    println!("The total distance for rearranged program is: {}", rear_sum_distance);



}

