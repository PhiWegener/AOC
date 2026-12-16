use std::{collections::HashSet};

pub fn solve(input: &str) -> i32 {
    let sum;
    let mut actions: HashSet<i32> = HashSet::new();
    let mut buttons: Vec<&str> = Vec::new();
    for line in input.lines() {
        for button in line.split(" ") {
            buttons.push(button.trim_matches(|c| c == '[' || c == ']'));
        }
    }
    let mut last_len = 0;
    actions.insert(0);
    let mut last_round: Vec<i32> = Vec::new();
    last_round.push(0);
    loop{
        if actions.len() == last_len {
            break;
        }
        last_len = actions.len();
        let mut next_round: Vec<i32> = Vec::new();
        for val in &last_round {
            for button in &buttons {
                if button.contains('*') {
                    let res = multiply(*val, button);
                    if res >= 10000 {
                        continue;
                    }
                    if actions.insert(res) {
                        next_round.push(res);
                    }
                    continue;
                }
                if button.contains('/') {
                    let res = devide(*val, button);
                    if res >= 10000 {
                        continue;
                    }
                    if actions.insert(res) {
                        next_round.push(res);
                    }
                    continue;
                }
                if button.contains('>') {
                    let res = swap(*val, button);
                    if res >= 10000 {
                        continue;
                    }
                    if actions.insert(res) {
                        next_round.push(res);
                    }
                    continue;
                }
                if button == &"oct" {
                    let res = oct(*val);
                    if res >= 10000 {
                        continue;
                    }
                    if actions.insert(res) {
                        next_round.push(res);
                    }
                    continue;
                }
                if button == &"bksp" {
                    let res = bksp(*val);
                    if res >= 10000 {
                        continue;
                    }
                    if actions.insert(res) {
                        next_round.push(res);
                    }
                    continue;
                }
                let res = add(*val, button);
                if res >= 10000 {
                    continue;
                }
                if actions.insert(res) {
                    next_round.push(res);
                }   
            }
        }
        last_round = next_round;
    }
    sum = actions.iter().sum();
    sum
}

fn add(input: i32, number_to_add: &str) -> i32 {
    let summand: i32 = number_to_add.parse().unwrap();
    return input * 10 + summand;
}
fn multiply(input: i32, number_to_multiply: &str) -> i32 {
    let multiplier: i32 = number_to_multiply
        .trim_matches(|c| c == '*')
        .parse()
        .unwrap();
    return input * multiplier;
}
fn devide(input: i32, number_to_devide: &str) -> i32 {
    let devider: i32 = number_to_devide
    .trim_matches(|c| c == '/')
    .parse()
    .unwrap();
    return input / devider;
}
fn swap(input: i32, numbers_to_swap: &str) -> i32 {
    let (orig_number, swap_number) = numbers_to_swap
    .split_once("->")
    .unwrap();
    let inputstr = input
    .to_string()
    .replace(orig_number, swap_number);
    return inputstr
    .parse()
    .unwrap();
}
fn oct(input: i32) -> i32 {
    let octal = format!("{:o}", input);
    return octal
    .parse()
    .unwrap();
}
fn bksp(input: i32) -> i32 {
    return input / 10;
}
