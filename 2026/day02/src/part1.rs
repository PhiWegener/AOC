pub fn solve(input: &str) -> usize {

    // let contents = input;

    let color_pos: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut steps = 0;
    let mut current_char = 'r';
    for letter in input.trim().chars(){
        let cur_char_pos = color_pos.iter().position(|&c| c == current_char).unwrap();
        let next_char_pos = color_pos.iter().position(|&c| c == letter).unwrap();
        if cur_char_pos == next_char_pos {
            steps += 6;
            // println!("cur_char: {} cur_char_pos: {} next_char: {} next_char_pos: {} steps to add: {}", current_char, cur_char_pos, letter, next_char_pos, 6);
        }
        else if cur_char_pos < next_char_pos {
            steps += next_char_pos - cur_char_pos;
            // println!("cur_char: {} cur_char_pos: {} next_char: {} next_char_pos: {} steps to add: {}", current_char, cur_char_pos, letter, next_char_pos, next_char_pos - cur_char_pos);
        } else if cur_char_pos > next_char_pos {
            steps +=  6 - cur_char_pos + next_char_pos;
            // println!("cur_char: {} cur_char_pos: {} next_char: {} next_char_pos: {} steps to add: {}", current_char, cur_char_pos, letter, next_char_pos, cur_char_pos - next_char_pos);
        }
        // println!("steps: {}", steps);
        current_char = letter;
        
    }
    return steps;
}