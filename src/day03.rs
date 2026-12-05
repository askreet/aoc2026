use std::fs::read_to_string;

use crate::shared::*;

pub struct Day03;

impl Solution for Day03 {
    fn part1(&self) -> Result<String> {
        let input = read_to_string("inputs/day03.txt")?;

        return part1(input.trim_end()).map(|v| v.to_string());
    }

    fn part2(&self) -> Result<String> {
        let input = read_to_string("inputs/day03.txt")?;

        return part2(input.trim_end()).map(|v| v.to_string());
    }
}

fn part1(input: &str) -> Result<u32> {
    let cg = CharGrid::from_str(input)?;
    if cg.width() != cg.height() {
        return Err(Error::new("grid is not a square"));
    }

    let mut ct = 0;
    for sz in 2..=cg.width() {
        for x in 0..=cg.width() - sz {
            for y in 0..=cg.width() - sz {
                if cg.at(x, y) == '#'
                    && cg.at(x + sz - 1, y) == '#'
                    && cg.at(x + sz - 1, y + sz - 1) == '#'
                    && cg.at(x, y + sz - 1) == '#'
                {
                    ct += 1;
                }
            }
        }
    }

    Ok(ct)
}

fn part2(input: &str) -> Result<u32> {
    let cg = CharGrid::from_str(input)?;
    if cg.width() != cg.height() {
        return Err(Error::new("grid is not a square"));
    }

    let mut ct = 0;
    for sz in 2..=cg.width() {
        for skew in 0..=sz - 2 {
            for x in 0..=cg.width() - sz {
                for y in 0..=cg.width() - sz {
                    if cg.at(x + skew, y) == '#'
                        && cg.at(x + sz - 1, y + skew) == '#'
                        && cg.at(x + sz - 1 - skew, y + sz - 1) == '#'
                        && cg.at(x, y + sz - 1 - skew) == '#'
                    {
                        ct += 1;
                    }
                }
            }
        }
    }

    Ok(ct)
}

#[test]
fn test_part1() {
    let examples: Vec<_> = include_str!("./day03_examples1.txt")
        .split("\n\n")
        .collect();

    // For example, each of these small maps contains one square:
    for ex in &examples[1..=4] {
        assert_eq!(part1(ex.trim()), Ok(1));
    }

    // These maps each contain two squares:
    for ex in &examples[6..=9] {
        assert_eq!(part1(ex.trim()), Ok(2));
    }

    // This map contains 5 squares (four small and one large):
    assert_eq!(part1(examples[11].trim()), Ok(5));

    // This map contains 30 squares:
    assert_eq!(part1(examples[13].trim()), Ok(30));
}

#[test]
fn test_part2() {
    let examples: Vec<_> = include_str!("./day03_examples2.txt")
        .split("\n\n")
        .collect();

    // Your job is once again to count squares, but now, you'll need to include squares at any rotation. For example, these maps each contain one square:
    for ex in &examples[1..=4] {
        assert_eq!(part2(ex.trim()), Ok(1));
    }

    // These maps each contain 6 squares (four small squares, a medium square, and a large square):
    for ex in &examples[6..=7] {
        assert_eq!(part2(ex.trim()), Ok(6));
    }

    // This map contains 5 squares:
    assert_eq!(part2(examples[9].trim()), Ok(5));

    // This map contains 196 squares:
    assert_eq!(part2(examples[11].trim()), Ok(196));
}
