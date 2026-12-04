use std::fs::read_to_string;

use crate::shared::*;

pub struct Day02;

impl Solution for Day02 {
    fn part1(&self) -> Result<String> {
        let input = read_to_string("inputs/day02.txt")?;

        return part1(input.trim_end()).map(|v| v.to_string());
    }

    fn part2(&self) -> Result<String> {
        let input = read_to_string("inputs/day02.txt")?;

        return part2(input.trim_end()).map(|v| v.to_string());
    }
}

fn part1(input: &str) -> Result<usize> {
    if let Some(e) = validate_input(input) {
        return Err(e);
    }

    let pattern = [b'r', b'o', b'y', b'g', b'b', b'v'];
    let mut distance = 0;

    for c in input.bytes() {
        distance += 1;

        while pattern[distance % pattern.len()] != c {
            distance += 1;
        }
    }

    Ok(distance)
}

fn part2(input: &str) -> Result<usize> {
    if let Some(e) = validate_input(input) {
        return Err(e);
    }

    let pattern = [b'r', b'o', b'y', b'g', b'b', b'v'];
    let mut distance = 0;

    // Optimal order to use instructions in.
    for this_char in [b'r', b'v', b'b', b'g', b'y', b'o'] {
        for c in input.bytes() {
            if c == this_char {
                distance += 1;

                while pattern[distance % pattern.len()] != c {
                    distance += 1;
                }
            }
        }
    }

    Ok(distance)
}

fn validate_input(input: &str) -> Option<Error> {
    for (idx, c) in input.bytes().enumerate() {
        match c {
            b'r' | b'o' | b'y' | b'g' | b'b' | b'v' => {}
            b => {
                return Some(Error::new(&format!(
                    "invalid byte in input string at pos {idx}: '{b}'"
                )));
            }
        }
    }

    None
}

#[test]
fn test_part1() {
    assert_eq!(part1("roygbv").unwrap(), 11);
    assert_eq!(part1("vbgyor").unwrap(), 30);
    assert_eq!(part1("vvvvvv").unwrap(), 35);
}

#[test]
fn test_part1_err() {
    assert!(part1("vvvvvvx").is_err())
}

#[test]
fn test_part2() {
    assert_eq!(part2("vrvbvg").unwrap(), 33);
    assert_eq!(part2("groovyyoyo").unwrap(), 55);
    assert_eq!(part2("roygbvroygbvroygbv").unwrap(), 103);
}
