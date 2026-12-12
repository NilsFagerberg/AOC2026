use std::{collections::{VecDeque, vec_deque}, io::{Error, SeekFrom::Current}, str};

use crate::match_result::{actual_match, non_match, potential_match};

fn pattern_match(code: &[u8], line: &[u8]) -> bool {
    for entry in 0..line.len() {
        let c = code[entry % code.len()];
        let m = line[entry];
        if (m != b'?' && c != m) {
            return false;
        }
    }
    return true;
}

#[derive(PartialEq)]
enum match_result {
    potential_match,
    actual_match,
    non_match
}

fn pattern_match_v2(code: &[u8], line: &[u8]) -> match_result {
    if code.len() == 0 {
        return potential_match;
    }
    for entry in 0..line.len() {
        let c = code[entry % code.len()];
        let m = line[entry];
        
        if (m != b'?' && c != m) {
            if entry >= code.len() {
                return potential_match;
            }
            return non_match;
        }
    }

    return actual_match;
}

fn rec_matching(code: &[u8], line: &[u8]) -> Option<i32> {
    let mr = pattern_match_v2(code, line);
    if mr == actual_match {
        return Some(code.len() as i32);
    } else if mr == non_match {
        return None;
    }
    let colours = "roygbv";

    for c in colours.chars() {
        let mut input = code.to_vec();
        input.push(c as u8);
        match rec_matching(&input, line) {
            Some(x) => return Some(x),
            None => ()
        }
    }
    return None;
}

fn part1(file_path: &str) -> Result<i32, Error> {
    let file = std::fs::read_to_string(file_path)?;
    let mut res: i32 = 0;

    for line in file.lines() {
        let line_as_bytes = line.as_bytes();
        let colours = "roygbv";
        let mut potential_barcodes: VecDeque<String> = VecDeque::from([
            "r".to_string(),
            "o".to_string(),
            "y".to_string(),
            "g".to_string(),
            "b".to_string(),
            "v".to_string(),
        ]);
        let mut current = potential_barcodes.pop_front().expect("Empty list of potentials!");

        while !pattern_match(current.as_bytes(), line_as_bytes) {
            for c in colours.chars() {
                let mut new = current.clone();
                new.push(c);
                potential_barcodes.push_back(new);
            }
            current = potential_barcodes.pop_front().expect("Empty list of potentials!");
        }
        res += current.len() as i32;
    }

    Ok(res)
}

fn part2(file_path: &str) -> Result<i32, Error> {
    let file = std::fs::read_to_string(file_path)?;

    let mut maxicode: String = String::new();
    for line in file.lines() {
        maxicode.push_str(line);
    }
    let line_as_bytes = maxicode.as_bytes();

    let res = rec_matching(&[], line_as_bytes);

    Ok(res.unwrap())
}

fn main () {
    // Part 1
    let res_part1 = part1("day4/input/actual.txt").expect("An error occurred!");
    println!("part 1: {res_part1}");

    // Part 2
    //let res_part2 = part2("day4/input/actual.txt").expect("An error occurred!");
    //println!("part 2: {res_part2}")
}

#[test]
fn test_part1() {

    let res = part1("day4/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 16);
}

#[test]
fn test_part2() {

    let res = part2("day4/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 16);
}