use std::collections::HashMap;

pub fn solve(input: &str) -> i32 {
    // let contents = input;

    let color_pos: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut steps = 0;
    let mut current_char = 'r';
    let mut chars: HashMap<char, i32> = HashMap::new();
    
    for &color in &color_pos {
        chars.insert(color, 0);
    } 

    for letter in input.trim().chars(){
        chars.insert(letter, chars[&letter] + 1);
    }

    while chars.values().sum::<i32>() > 0 {
        let anzahl = chars.get(&current_char).copied().unwrap();
        if anzahl > 0 {
            steps += 6 * anzahl;
            chars.insert(current_char, 0);
            continue;
        }
        let mut pot_distances: Vec<(char, usize)> = Vec::new();
        let cur_char_pos = color_pos.iter().position(|&c| c == current_char).unwrap();
        for &letter in &color_pos {
            let next_char_pos = color_pos.iter().position(|&c| c == letter).unwrap();
            if cur_char_pos < next_char_pos {
                pot_distances.push((letter, next_char_pos - cur_char_pos));    
            } else if cur_char_pos > next_char_pos {
                pot_distances.push((letter, 6 - cur_char_pos + next_char_pos));
            }
        }
        pot_distances.sort_by(|a, b| b.1.cmp(&a.1));
        for dist in pot_distances {
            if chars.get(&dist.0).copied().unwrap() == 0 {
                continue;
            }
            current_char = dist.0;
            steps += dist.1 as i32;
            chars.insert(current_char, chars[&current_char] - 1);
            break;
        }
    }

    return steps;
}