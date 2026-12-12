use std::io::Error;

fn part1(file_path: &str) -> Result<i32, Error> {
    let file = std::fs::read_to_string(file_path)?;
    let mut res = 0;

    let mut trees = Vec::new();
    let mut col = 0;
    let mut row = 0;

    for line in file.lines() {
        row = 0;
        for c in line.chars() {
            if c == '#' {
                trees.push((row, col));
            }
            row += 1;
        }
        col += 1
    }

    for tree in &trees {
        for potential_square in trees.iter().filter(| t | t.1 == tree.1 && t.0 > tree.0) {
            let dist = potential_square.1 - tree.1;
            // (0, 0) x (0, 4) => (4, 0) x (4, 4)
            if trees.contains(&(tree.0, tree.1 + dist)) && trees.contains(&(potential_square.0, potential_square.1 + dist)) {
                res += 1;
            }
        }
    }

    Ok(res)
}

fn part2(file_path: &str) -> Result<i32, Error> {

    let file = std::fs::read_to_string(file_path)?;
    let mut res = 0;

    let mut trees = Vec::new();
    let mut col = 0;
    let mut row = 0;

    for line in file.lines() {
        row = 0;
        for c in line.chars() {
            if c == '#' {
                trees.push((row, col));
            }
            row += 1;
        }
        col += 1
    }

    for tree in &trees {
        for potential_square in trees.iter().filter(| t | t.1 > tree.1 || (t.1 == tree.1 && t.0 > tree.0)) {
            // e.g. tree (4, 0), potential square (0, 2)
            let x_dist = potential_square.0 - tree.0; // 4
            let y_dist = potential_square.1 - tree.1; // -2
            // (4, 0) x (0, 2) => (6, 4) x (2, 6)
            if trees.contains(&(tree.0 - y_dist, tree.1 + x_dist)) && trees.contains(&(potential_square.0 - y_dist, potential_square.1 + x_dist)) {
                res += 1;
            }
        }
    }

    Ok(res / 2)
}

fn main () {
    // Part 1
    let res_part1 = part1("day3/input/actual.txt").expect("An error occurred!");
    println!("part 1: {res_part1}");

    // Part 2
    let res_part2 = part2("day3/input/actual.txt").expect("An error occurred!");
    println!("part 2: {res_part2}")
}

#[test]
fn test_part1() {

    let res = part1("day3/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 0);
}

#[test]
fn test_part2() {

    let res = part2("day3/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 1);
}