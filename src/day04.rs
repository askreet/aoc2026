use std::{cmp::min, fs::read_to_string};

use crate::shared::*;

pub struct Day04;

impl Solution for Day04 {
    fn part1(&self) -> Result<String> {
        let input = read_to_string("inputs/day04.txt")?;

        return Ok(part1(input.trim_end()).to_string());
    }

    fn part2(&self) -> Result<String> {
        let input = read_to_string("inputs/day04.txt")?;

        return Ok(part2(input.trim_end()).to_string());
    }
}

fn part1(input: &str) -> usize {
    input.lines().map(|l| min_instructions(l)).sum()
}

#[test]
fn test_part1() {
    assert_eq!(part1(include_str!("./day04_examples1.txt")), 16);
}

fn part2(input: &str) -> usize {
    let fixed = input.replace("\n", "");

    min_instructions(&fixed)
}

#[test]
fn test_part2() {
    assert_eq!(part2(include_str!("./day04_examples2.txt")), 16);
}

fn min_instructions(code: &str) -> usize {
    'len: for len in 1..=code.len() {
        for lpos in (0..code.len() - len).step_by(len) {
            for rpos in (lpos + len..code.len()).step_by(len) {
                let left = &code[lpos..lpos + len];
                let right = &code[rpos..min(rpos + len, code.len())];

                if !compatible(left, right) {
                    continue 'len;
                }
            }
        }

        return len;
    }

    unreachable!()
}

#[test]
fn test_min_instructions() {
    assert_eq!(min_instructions("rgbrgbrgbr"), 3);
    assert_eq!(min_instructions("?rv"), 2);
    assert_eq!(min_instructions("o??v???y"), 5);
    assert_eq!(min_instructions("??bg?v??"), 4);
    assert_eq!(min_instructions("??b?????"), 1);
    assert_eq!(min_instructions("???"), 1);
}

fn compatible(left: &str, right: &str) -> bool {
    !left
        .bytes()
        .zip(right.bytes())
        .any(|(l, r)| l != b'?' && r != b'?' && l != r)
}

#[test]
fn test_compatible() {
    assert!(compatible("rgb", "rgb"));
    assert!(compatible("?v", "bv"));
    assert!(compatible("???", "rgb"));
    assert!(compatible("rgb", "r"));

    assert!(!compatible("rgb", "bgr"));
    assert!(!compatible("rgbb", "rgbv"));
}
