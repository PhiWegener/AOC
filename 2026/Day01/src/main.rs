use std::{collections::HashMap, time::Instant};

fn main() {
    let start = Instant::now();
    let contents = include_str!("../input.txt");
    // let contents = include_str!("../example.txt");
    let mut numbers = HashMap::new();

    for line in contents.lines() {
        if numbers.contains_key(line) {
            numbers.insert(line, numbers[line] + 1);
            continue;
        }
        numbers.insert(line, 1);
    }

    let mut ordered: Vec<(&str, &i64)> = numbers.iter().map(|(&k, v)| (k, v)).collect();

    ordered.sort_by(|a, b| b.1.cmp(a.1));

    let mut result1 = 1;
    for i in 0..=2 {
        result1 = result1 * ordered[i].0.parse::<i64>().expect("Not a valid Number!");
    }

    ordered.sort_by(|a, b| a.1.cmp(b.1));

    let mut result2 = 1;
    for i in 0..=2 {
        result2 = result2 * ordered[i].0.parse::<i64>().expect("Not a valid Number!");
    }

    println!("Ergebnis 1: {}", result1);
    println!("Ergebnis 2: {}", result2);
    println!("Laufzeit: {:?}", start.elapsed());
}