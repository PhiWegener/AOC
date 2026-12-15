use std::collections::HashSet;

pub fn solve(input: &str) -> i32{
    let mut trees: Vec<(i32, i32)> = Vec::new();
    let mut trees_set: HashSet<(i32, i32)> = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, sym) in line.trim().chars().enumerate() {
            if sym == '#' {
                trees.push((x as i32, y as i32));
                trees_set.insert((x as i32, y as i32));
            }
        }
    }

    let mut squares = 0;
    for tree_pos_a in trees.iter().copied() {
        for tree_pos_b in trees.iter().copied() {
            if tree_pos_b.0 <= tree_pos_a.0 {
                continue;
            }
            if tree_pos_b.1 < tree_pos_a.1 {
                continue;
            }
            let dx = tree_pos_b.0 - tree_pos_a.0;
            let dy = tree_pos_b.1 - tree_pos_a.1;
            let dist_vec = (-dy, dx);
            let tree_pos_c = (tree_pos_a.0 - dist_vec.0, tree_pos_a.1 - dist_vec.1);
            if !trees_set.contains(&tree_pos_c){
                continue;
            }
            let tree_pos_d = (tree_pos_b.0 - dist_vec.0, tree_pos_b.1 - dist_vec.1);
            if !trees_set.contains(&tree_pos_d) {
                continue;
            }
            squares += 1;
        }
    }
    // println!("{squares}");
    return squares;
}