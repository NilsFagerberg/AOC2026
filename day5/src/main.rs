use std::io::Error;
use std::collections::HashSet;

fn append(c: &char, nbr: &mut Vec<char>) -> () {
    if nbr.len() == 1 && nbr[0] == '0' {
        nbr[0] = *c;
    }
    nbr.push(*c);
}

fn mul(c: &char, nbr: &mut Vec<char>) -> () {
    if nbr.len() == 0 {
        nbr.push('0');
        return;
    }
    let c_num = c.to_digit(10).expect("NaN!");

    let nbr_as_str: String = nbr.iter().collect();
    let nbr_as_num = nbr_as_str.parse::<u32>().expect("NaN!");

    let res = c_num * nbr_as_num;
    let ret: Vec<char> = res.to_string().chars().collect();

    *nbr = ret;
}

fn div(c: &char, nbr: &mut Vec<char>) -> () {
    if nbr.len() == 0 {
        nbr.push('0');
        return;
    }
    let c_num = c.to_digit(10).expect("NaN!");

    let nbr_as_str: String = nbr.iter().collect();
    let nbr_as_num = nbr_as_str.parse::<u32>().expect("NaN!");

    let res = nbr_as_num / c_num;
    let ret: Vec<char> = res.to_string().chars().collect();

    *nbr = ret;
}

fn replace(from: &char, to: &char, nbr: &mut Vec<char>) -> () {
    if (nbr.len() == 0) {
        nbr.push(*to);
        return;
    }
    let from_as_str = from.to_string();
    let to_as_str = to.to_string();
    let nbr_as_str: String = nbr.iter().collect();

    let ret: Vec<char> = nbr_as_str.replace(&from_as_str, &to_as_str).chars().collect();

    *nbr = ret;
}

fn to_oct(nbr: &mut Vec<char>) -> () {
    if nbr.len() == 0 {
        nbr.push('0');
        return;
    }
    let nbr_as_str: String = nbr.iter().collect();
    let nbr_as_num = nbr_as_str.parse::<u32>().expect("NaN!");
    let ret: Vec<char> = format!("{nbr_as_num:o}").chars().collect();

    *nbr = ret;
}

fn bksp(nbr: &mut Vec<char>) -> () {
    if nbr.len() <= 1 {
        *nbr = Vec::from(['0']);
    } else {
        nbr.pop();
    }
}

fn parse_and_execute(nbr: &mut Vec<char>, command: &str) -> () {
    /*
    [A] -> Append A
    [A->B] -> Replace A, B
    */
    if command.contains("bksp") {
        return bksp(nbr);
    } else if command.contains("oct") {
        return to_oct(nbr);
    } else if command.contains("*") {
        let x = command.strip_circumfix("[*", "]").expect("no mul operand!").chars().next().unwrap();
        return mul(&x, nbr);
    } else if command.contains("/") {
        let x = command.strip_circumfix("[/", "]").expect("no div operand!").chars().next().unwrap();
        return div(&x, nbr);
    } else if command.contains("->") {
        let x = command.strip_prefix("[").expect("no from operand!").chars().next().unwrap();
        let y = command.strip_suffix("]").expect("no to operand!").chars().next_back().unwrap();
        return replace(&x, &y, nbr);
    }
    let x = command.strip_prefix("[").expect("no append operand!").chars().next().unwrap();
    return append(&x, nbr);
}

fn day5_part1(file_path: &str) -> Result<u32, Error> {
    let file: String = std::fs::read_to_string(file_path)?;
    let mut res = 0;

    let mut numbers = HashSet::<u32>::new();

    let v : Vec<&str> = file.split_whitespace().collect();

    for i in 0..v.len() {
        for j in 0..v.len() {
            for k in 0..v.len() {
                let mut number = Vec::<char>::new();
                parse_and_execute(&mut number, v[i]);
                parse_and_execute(&mut number, v[j]);
                parse_and_execute(&mut number, v[k]);
                let nbr_as_str: String = number.iter().collect();
                let nbr_as_num = nbr_as_str.parse::<u32>().expect("NaN!");
                numbers.insert(nbr_as_num);
            }
        }
    }

    Ok(numbers.iter().sum())
}

fn day5_part2(file_path: &str) -> Result<u32, Error> {
    let file: String = std::fs::read_to_string(file_path)?;
    let commands: Vec<&str> = file.split_whitespace().collect();

    let mut numbers = HashSet::<u32>::new();
    let mut instructions = HashSet::<Vec<char>>::new();
    let mut visited = HashSet::<Vec<char>>::new();

    let initial = Vec::from(['0']);

    instructions.insert(initial);

    while !instructions.is_empty() {
        let val:Vec<char> = instructions.iter().next().unwrap().to_vec();
        if visited.contains(&val) {
            instructions.remove(&val);
            continue;
        }
        for command in &commands {
            let mut temp_val = val.clone();
            parse_and_execute(&mut temp_val, command);
            if temp_val.len() <= 4 {
                instructions.insert(temp_val);
            }
        }
        let val_as_str: String = val.iter().collect();
        let val_as_num = val_as_str.parse::<u32>().expect("NaN!");
        visited.insert(val);
        numbers.insert(val_as_num);
    }
    Ok(numbers.iter().sum())
}

fn main () {
    // Part 1
    let res_part1 = day5_part1("day5/input/actual.txt").expect("An error occurred!");
    println!("part 1 sum: {res_part1}");

    // Part 2
    let res_part2 = day5_part2("day5/input/actual.txt").expect("An error occurred!");
    println!("part 2 sum: {res_part2}")
}

#[test]
fn test_part1() {

    let res = day5_part1("day5/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 4268);
}

#[test]
fn test_part2() {

    let res = day5_part2("day5/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 35332647);
}