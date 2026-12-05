use std::collections::HashSet;

use crate::shared::*;

pub struct Day05;

impl Solution for Day05 {
    fn part1(&self, input: &str) -> Result<String> {
        part1(input).map(|v| v.to_string())
    }

    fn part2(&self, input: &str) -> Result<String> {
        part2(input).map(|v| v.to_string())
    }
}

#[derive(Debug, PartialEq, Clone)]
enum Button {
    Input(u32),
    Mul(u32),
    Div(u32),
    Transpose(u32, u32),
    Octal,
    Backspace,

    // The null button represents not pressing a button during a permutation
    Null,
}

fn parse_buttons(input: &str) -> Result<Vec<Button>> {
    let mut result = Vec::new();

    let is_num = |b: &u8| *b >= 48 && *b <= 57;
    let to_num = |b: &u8| *b as u32 - 48;

    for bytes in input.as_bytes().split(|b| *b == b' ') {
        let button = match bytes {
            [b'[', v, b']'] if is_num(v) => Button::Input(to_num(v)),
            [b'[', b'*', v, b']'] if is_num(v) => Button::Mul(to_num(v)),
            [b'[', b'/', v, b']'] if is_num(v) => Button::Div(to_num(v)),
            [b'[', from, b'-', b'>', to, b']'] if is_num(from) && is_num(to) => {
                Button::Transpose(to_num(from), to_num(to))
            }
            [b'[', b'o', b'c', b't', b']'] => Button::Octal,
            [b'[', b'b', b'k', b's', b'p', b']'] => Button::Backspace,

            _ => {
                return Err(Error::new(&format!("unexpected input: {:?}", bytes)));
            }
        };

        result.push(button);
    }

    Ok(result)
}

#[test]
fn test_parse_buttons() {
    use Button::*;

    assert_eq!(
        parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap(),
        vec![Input(9), Mul(9), Div(2), Transpose(1, 9), Octal, Backspace],
    );
}

#[derive(Debug, Clone)]
struct FancyMicrowave {
    digits: Vec<u32>,
}

impl FancyMicrowave {
    // Returns whether the input was accepted (i.e., did it exceed the input limit).
    fn press(&mut self, button: &Button) -> bool {
        match button {
            Button::Input(v) => {
                self.digits.push(*v);
            }
            Button::Mul(v) => {
                let new_value = self.value() * v;
                self.set_value(new_value, 10);
            }
            Button::Div(v) => {
                let new_value = self.value() / v;
                self.set_value(new_value, 10);
            }
            Button::Transpose(from, to) => {
                if self.digits.len() == 0 {
                    self.digits.push(*to);
                } else {
                    self.digits.iter_mut().for_each(|v| {
                        if *v == *from {
                            *v = *to
                        }
                    });
                }
            }
            Button::Octal => self.set_value(self.value(), 8),
            Button::Backspace => {
                self.digits.pop();
            }
            Button::Null => {}
        }

        true
    }

    fn value(&self) -> u32 {
        let mut v = 0;
        for digit in self.digits.iter() {
            v *= 10;
            v += *digit;
        }
        return v;
    }

    fn set_value(&mut self, mut v: u32, base: u32) {
        self.digits.clear();

        while v > 0 {
            let this_place_value = v % base;
            self.digits.insert(0, this_place_value);
            v -= this_place_value;
            v /= base;
        }
    }

    fn reset(&mut self) {
        self.digits.clear();
    }

    fn new() -> Self {
        Self {
            digits: Vec::with_capacity(4),
        }
    }

    #[cfg(test)]
    fn press_many_value(buttons: &[Button]) -> u32 {
        let mut fm = Self::new();

        for button in buttons {
            fm.press(button);
        }

        fm.value()
    }
}

#[test]
fn test_press() {
    use Button::*;

    assert_eq!(0, FancyMicrowave::press_many_value(&[Null, Null, Null]));
    assert_eq!(
        9,
        FancyMicrowave::press_many_value(&[Input(9), Mul(9), Div(9)])
    );
    assert_eq!(
        89,
        FancyMicrowave::press_many_value(&[Input(9), Mul(9), Transpose(1, 9)])
    );
    assert_eq!(
        5,
        FancyMicrowave::press_many_value(&[Input(9), Octal, Div(2)])
    );
    assert_eq!(
        8,
        FancyMicrowave::press_many_value(&[Input(9), Mul(9), Backspace])
    );

    // round down division
    assert_eq!(
        2,
        FancyMicrowave::press_many_value(&[Input(1), Input(1), Input(8), Div(7), Div(7)])
    );

    // transpose 0
    assert_eq!(8, FancyMicrowave::press_many_value(&[Transpose(0, 8)]));
}

fn part1(input: &str) -> Result<u32> {
    let mut buttons = parse_buttons(input)?;

    // Pressing no button is an option.
    buttons.push(Button::Null);

    let mut hs = HashSet::new();
    let mut fm = FancyMicrowave::new();

    for permutation in permutations(3, &buttons) {
        for button in permutation {
            fm.press(&button);
        }
        hs.insert(fm.value());
        fm.reset();
    }

    Ok(hs.into_iter().sum())
}

#[test]
fn test_part1() {
    assert_eq!(4268, part1("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap());
    assert_eq!(
        21037,
        part1("[1->9] [*6] [6] [*9] [oct] [3] [bksp] [0->9] [/2]").unwrap()
    );
}

fn part2(input: &str) -> Result<u32> {
    let buttons = parse_buttons(input)?;

    let mut to_search = vec![0];

    let mut seen = HashSet::new();
    let mut fm = FancyMicrowave::new();

    while let Some(start) = to_search.pop() {
        for button in &buttons {
            fm.set_value(start, 10);
            fm.press(button);

            if fm.digits.len() <= 4 {
                let new_value = fm.value();

                if seen.insert(new_value) {
                    to_search.push(new_value);
                }
            }
        }
    }

    Ok(seen.into_iter().sum())
}

#[test]
fn test_part2() {
    assert_eq!(
        35332647,
        part2("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap()
    );
}
