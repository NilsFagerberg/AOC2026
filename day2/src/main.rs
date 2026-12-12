use std::{io::Error, string};

// pattern: roygbv...
fn dist(from: char, to: char) -> i32 {
    let mut pattern = "roygbvroygbv".chars();
    let mut c = pattern.next().expect("pattern empty!");
    while c != from {
        c = pattern.next().expect("unexpected end of pattern!");
    }
    let mut ret = 1;
    c = pattern.next().expect("unexpected end of pattern!");
    while c != to {
        ret += 1;
        c = pattern.next().expect("unexpected end of pattern!");
    }
    return ret;
}

fn part1(file_path: &str) -> Result<i32, Error> {
    let file = std::fs::read_to_string(file_path)?;

    let mut chars = file.chars();
    let mut current = chars.next().expect("command empty!");

    let mut res = dist('r', current);

    while true {
        let mut next = chars.next();

        match next {
            Some(c) => {
                res += dist(current, c);
                current = c;
            },
            None => break,
        }
    }

    Ok(res)
}

fn part2(file_path: &str) -> Result<i32, Error> {

    let mut file = std::fs::read_to_string(file_path)?;

    let mut current = file.remove(file.find('r').expect("unexpected input, no r char present in command"));
    let mut res = dist('r', current);

    // pattern: "roygbv..."
    for color in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let mut it = file.chars().filter(|c| *c == color);

        while true {
            let mut next = it.next();

            match next {
                Some(c) => {
                    res += dist(current, c);
                    current = c;
                },
                None => break,
            }
        }
    }

    Ok(res)
}

fn main () {
    // Part 1
    let res_part1 = part1("day2/input/actual.txt").expect("An error occurred!");
    println!("part 1: {res_part1}");

    // Part 2
    let res_part2 = part2("day2/input/actual.txt").expect("An error occurred!");
    println!("part 2: {res_part2}")
}

#[test]
fn test_part1() {

    let res = part1("day2/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 11);
}

#[test]
fn test_part2() {

    let res = part2("day2/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 55);
}