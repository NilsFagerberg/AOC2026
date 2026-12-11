use std::io::Error;
use std::collections::HashSet;

fn append(c: &char, nbr: &mut Vec::<char>) -> () {
    if nbr[0] == '0' {
        nbr[0] = *c;
    } else {
        nbr.push(*c);
    }
}

fn mul(c: &char, nbr: &mut Vec::<char>) -> () {

}

fn div(c: &char, nbr: &mut Vec::<char>) -> () {

}

fn replace(c: &char, nbr: &mut Vec::<char>) -> () {

}

fn to_oct(c: &char, nbr: &mut Vec::<char>) -> () {

}

fn bksp(c: &char, nbr: &mut Vec::<char>) -> () {

}

fn day5_part1(file_path: &str) -> Result<i32, Error> {
    let file = std::fs::read_to_string(file_path)?;
    let mut res = 0;
    let mut numbers = HashSet::<i32>::new();

    for line in file.lines() {

    }

    Ok(res)
}

fn day5_part2(file_path: &str) -> Result<i32, Error> {

    let file = std::fs::read_to_string(file_path)?;
    let mut res = 0;

    for line in file.lines() {
    }

    Ok(res)
}

fn main () {
    // Part 1
    let res_part1 = day5_part1("day5/input/actual.txt").expect("An error occurred!");
    println!("part 1 sum: {res_part1}");

    // Part 2
    //let res_part2 = day5_part2("day5/input/actual.txt").expect("An error occurred!");
    //println!("part 2 sum: {res_part2}")
}

#[test]
fn test_part1() {

    let res = day5_part1("day5/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 142);
}

#[test]
fn test_part2() {

    let res = day5_part2("day5/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 281);
}