use std::fs::read_to_string;

use crate::shared::*;

pub struct Day01;

impl Solution for Day01 {
    fn part1(&self) -> Result<String> {
        let input = read_to_string("inputs/day01.txt")?;

        return part1(&input).map(|v| v.to_string());
    }

    fn part2(&self) -> Result<String> {
        let input = read_to_string("inputs/day01.txt")?;

        return part2(&input).map(|v| v.to_string());
    }
}

// An OList maintains counts the occurrences of each value as they are inserted.
struct OList {
    list: Vec<(u32, usize)>,
}

impl OList {
    fn new() -> Self {
        OList { list: Vec::new() }
    }

    fn push(&mut self, v: u32) {
        for mut i in 0..self.list.len() {
            if self.list[i].0 == v {
                self.list[i].1 += 1;

                for j in (0..i).rev() {
                    if self.list[i].1 > self.list[j].1 {
                        self.list.swap(i, j);
                        i = j;
                    } else {
                        return;
                    }
                }

                return;
            }
        }

        self.list.push((v, 1));
    }

    fn top(&self, n: usize) -> Vec<u32> {
        self.list.iter().take(n).map(|t| t.0).collect()
    }

    fn bottom(&self, n: usize) -> Vec<u32> {
        self.list.iter().rev().take(n).map(|t| t.0).collect()
    }
}

#[test]
fn test_olist() {
    let mut ol = OList::new();
    ol.push(1);
    assert_eq!(vec![(1, 1)], ol.list);
    ol.push(2);
    assert_eq!(vec![(1, 1), (2, 1)], ol.list);
    ol.push(2);
    assert_eq!(vec![(2, 2), (1, 1)], ol.list);
    ol.push(3);
    assert_eq!(vec![(2, 2), (1, 1), (3, 1)], ol.list);
    ol.push(3);
    assert_eq!(vec![(2, 2), (3, 2), (1, 1)], ol.list);
    ol.push(3);
    assert_eq!(vec![(3, 3), (2, 2), (1, 1)], ol.list);
    assert_eq!(vec![3, 2], ol.top(2));
    assert_eq!(vec![1, 2], ol.bottom(2));
}

fn part1(input: &str) -> Result<u32> {
    let mut ol = OList::new();

    for line in input.lines() {
        ol.push(line.parse()?);
    }

    let v = ol.top(3).into_iter().reduce(|a, e| a * e);

    match v {
        Some(v) => Ok(v),
        None => Err(Error::new("reducer failed")),
    }
}

fn part2(input: &str) -> Result<u32> {
    let mut ol = OList::new();

    for line in input.lines() {
        ol.push(line.parse()?);
    }

    let v = ol.bottom(3).into_iter().reduce(|a, e| a * e);

    match v {
        Some(v) => Ok(v),
        None => Err(Error::new("reducer failed")),
    }
}

#[test]
fn test_part1() {
    let result =
        part1("57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76");
    assert_eq!(Ok(186276), result);
}

#[test]
fn test_part2() {
    let result =
        part2("57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76");
    assert_eq!(Ok(193050), result);
}
