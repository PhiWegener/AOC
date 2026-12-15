pub fn solve(input: &str) -> i32 {
    let mut trees: Vec<Vec<i32>> = Vec::new();
    for line in input.lines() {
        let mut row: Vec<i32> = Vec::new();
        for (x, sym) in line.trim().chars().enumerate() {
            if sym == '#' {
                row.push(x as i32);
            }
        }
        trees.push(row);
    }

    let mut squares = 0;
    for (y, row) in trees.iter().enumerate() {
        for i in 0..row.len() {
            for j in (i + 1)..row.len() {
                let distance = row[j] - row[i];
                let y2 = y + distance as usize;
                if y2 >= trees.len() {
                    continue;
                }
                if trees[y2].contains(&row[i]) && trees[y2].contains(&row[j]) {
                    squares += 1;
                }
            }
        }
    }
    // println!("{squares}");
    return squares;
}
