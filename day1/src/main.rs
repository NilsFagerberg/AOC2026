use std::io::Error;
use std::collections::BTreeMap;

fn day_part1(file_path: &str) -> Result<i32, Error> {
    let mut id_counts = BTreeMap::<i32, i32>::new();

    let file = std::fs::read_to_string(file_path)?;
    for line in file.lines() {
        let id = &line.parse::<i32>().expect("NaN!");

        if id_counts.contains_key(id) {
            *id_counts.get_mut(&id).expect("NaN!") += 1;
        } else {
            id_counts.insert(*id, 1);
        }
    } // parsing done

    let mut top_three = BTreeMap::<i32, i32>::new();

    for _i in [0..3] {
        let (key, value) = id_counts.pop_first().expect("Map empty!");
        top_three.insert(key, value);
    }

    for id_count in id_counts {
        let mut min = top_three.first_key_value().expect("top3 empty!");
        for top3_entry in &top_three {
            if (top3_entry.1 < min.1) {
                min = top3_entry.to_owned();
            }
        } // min is now the entry with the 3rd highest count so far

        if (id_count.1 > *min.1) {
            top_three.remove(min.0);
        }
    }

    let mut res = 0;
    Ok(res)
}

fn day_part2(file_path: &str) -> Result<i32, Error> {

    let file = std::fs::read_to_string(file_path)?;
    let mut res = 0;

    for line in file.lines() {
    }

    Ok(res)
}

fn main () {
    // Part 1
    let res_part1 = day_part1("day1/input/actual.txt").expect("An error occurred!");
    println!("part 1 sum: {res_part1}");

    // Part 2
    let res_part2 = day_part2("day1/input/actual.txt").expect("An error occurred!");
    println!("part 2 sum: {res_part2}")
}

#[test]
fn test_part1() {

    let res = day_part1("day1/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 186276);
}

#[test]
fn test_part2() {

    let res = day_part2("day1/input/test.txt");

    assert!(res.is_ok());
    assert_eq!(res.unwrap(), 281);
}