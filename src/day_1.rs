use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::fs::File;

const INPUT_FILENAME: &str = "src/day_1_input.txt";


pub fn solution() {
    let file = File::open(INPUT_FILENAME).expect("Can't open a file");
    let reader = BufReader::new(file);

    let mut id_count: HashMap<i128, i128> = HashMap::new();

    for line in reader.lines() {
        match line.expect("Couldn't parse the string").trim().parse::<i128>() {
            Ok(number) => {
                *id_count.entry(number).or_insert(0) += 1;
            }
            Err(_) => {}
        }
    }

    let mut kv_tuples: Vec<(&i128,&i128)> = id_count.iter().collect();

    kv_tuples.sort_by_key(|&(_, val)| std::cmp::Reverse(*val));

    let most_frequent_ids_prod = *kv_tuples[0].0 * *kv_tuples[1].0 * *kv_tuples[2].0;

    println!("The final product of three most frequent IDs is: {}", most_frequent_ids_prod);

    kv_tuples.sort_by_key(|&(_, val)| *val);

    let least_frequent_ids_prod = *kv_tuples[0].0 * *kv_tuples[1].0 * *kv_tuples[2].0;

    println!("The final product of three most frequent IDs is: {}", least_frequent_ids_prod);

}

