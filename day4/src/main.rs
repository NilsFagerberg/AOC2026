use std::io::Error;

fn day4_part1(file_path: &str) -> Result<i32, Error> {
    let file = std::fs::read_to_string(file_path)?;
    let mut res = 0;

    for line in file.lines() {}

    Ok(res)
}

fn day4_part2(file_path: &str) -> Result<i32, Error> {
    let file = std::fs::read_to_string(file_path)?;
    let mut res = 0;

    let mut maxicode = String::new();
    for line in file.lines() {
        maxicode.push_str(line);
    }
    let maxicode_as_bytes = maxicode.into_bytes();

    for len in 1..maxicode_as_bytes.len() {
        let mut code = String::new();
        for _i in 0..len {
            code.push('?');
        }

        let mut code_as_bytes = code.into_bytes();
        let code_len = code_as_bytes.len();
        let mut matches = true;

        for ix in 0..maxicode_as_bytes.len() {
            let a = maxicode_as_bytes[ix];
            if a == b'?' {
                continue;
            }
            let b = code_as_bytes[ix % code_len];
            if a != b {
                if b == b'?' {
                    code_as_bytes[ix % code_len] = a;
                    continue;
                }
                matches = false;
                break;
            }
        }
        if matches {
            return Ok(code_len as i32);
        }
    }

    Ok(res)
}

fn main() {
    // Part 1
    //let res_part1 = day_part1("day/input/actual.txt").expect("An error occurred!");
    //println!("part 1 sum: {res_part1}");

    // Part 2
    let res_part2 = day4_part2("day4/input/actual.txt").expect("An error occurred!");
    println!("part 2 sum: {res_part2}")
}

#[test]
fn test_part1() {
    let res = day4_part1("day4/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 142);
}

#[test]
fn test_part2() {
    let res = day4_part2("day4/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 16);
}
