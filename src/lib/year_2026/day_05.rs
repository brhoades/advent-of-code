use std::collections::HashSet;

use itertools::{repeat_n, Itertools};

use crate::prelude::*;

#[derive(PartialEq, Eq, Debug, Clone, Hash)]
enum Button {
    Append(String),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        use Button::*;
        let s = s.to_lowercase();
        let s = s.as_str();

        match s {
            "[oct]" => return Ok(Octal),
            "[bksp]" => return Ok(Backspace),
            s if !s.starts_with("[") && !s.ends_with("]") => {
                bail!("unknown button: '{s}'")
            }
            _s => (), // rust says all arms diverge without this?
        }

        let s = &s[1..(s.len() - 1)];
        match &s[0..1] {
            "*" => return Ok(Multiply(s[1..].parse()?)),
            "/" => return Ok(Divide(s[1..].parse()?)),
            _ => (),
        }

        if s.contains("->") {
            let (l, r) = s.split_once("->").unwrap();
            Ok(Replace(l.to_string(), r.to_string()))
        } else if s.chars().next().unwrap().is_numeric() {
            Ok(Append(s.to_string()))
        } else {
            bail!("unknown button: '{s}'")
        }
    }
}

// parses a list of possible buttons into our format
fn parse(input: &str) -> Result<Vec<Button>> {
    input.split_whitespace().map(Button::from_str).collect()
}

// Returns the microwave readout when pressing the passed buttons.
fn microwave<'a>(mut read: String, buttons: impl IntoIterator<Item = &'a Button>) -> String {
    for b in buttons {
        use Button::*;
        match b {
            Append(v) => {
                if read == "0" {
                    read = v.to_string();
                } else {
                    read.push_str(&v.to_string());
                }
            }
            Multiply(v) => {
                read = (read.parse::<u32>().unwrap() * v).to_string();
            }
            Divide(v) => {
                read = (read.parse::<u32>().unwrap() / v).to_string();
            }
            Replace(v, with) => {
                read = read.replace(v, with);
            }
            Octal => {
                read = format!("{:o}", read.parse::<u32>().unwrap());
            }
            Backspace => {
                if read == "0" || read.len() == 1 {
                    read = "0".to_string();
                } else {
                    read = read[0..(read.len() - 1)].to_string();
                }
            }
        }
    }

    read
}

fn brute_force_all_readings(buttons: &[Button]) -> Vec<String> {
    // naive solution #1: permute all options, calculate all readouts,
    // dedupe, and count. 9 permute 3 is only 504.
    repeat_n(buttons.iter(), 3)
        .multi_cartesian_product()
        .chain(repeat_n(buttons.iter(), 2).multi_cartesian_product())
        .chain(buttons.iter().map(|v| vec![v]))
        .map(|inputs| {
            println!("{inputs:?}");
            inputs
        })
        .map(|inputs| microwave("0".to_string(), inputs))
        .unique()
        .filter(|v| v != "0")
        .collect()
}

// Returns all possible display readings with a maximum display size of limit. Operations
// which exceed the length limit have no effect.
fn all_readings_with_max_length(buttons: &[Button], limit: usize) -> Vec<String> {
    let mut seen = HashSet::new();

    all_readings_inner("0".to_string(), buttons, limit, &mut seen);
    seen.into_iter().collect()
}

fn all_readings_inner(
    reading: String,
    all_buttons: &[Button],
    limit: usize,
    seen: &mut HashSet<String>,
) {
    for b in all_buttons {
        let reading = microwave(reading.clone(), std::slice::from_ref(b));
        if reading.len() > limit {
            continue;
        }
        if seen.contains(&reading) {
            continue;
        }
        seen.insert(reading.clone());
        all_readings_inner(reading, all_buttons, limit, seen);
    }
}

pub fn run(input: String) -> Result<()> {
    let buttons = parse(&input)?;

    let all = brute_force_all_readings(&buttons);

    println!(
        "pt1: {} total button output combos with sum {}",
        all.len(),
        all.iter()
            .map(|instr| instr.parse::<u32>().unwrap())
            .sum::<u32>(),
    );

    let limit_four = all_readings_with_max_length(&buttons, 4);
    println!(
        "pt2: {} total displays possible with four buttons, sum is {}",
        limit_four.len(),
        limit_four
            .iter()
            .map(|instr| instr.parse::<u32>().unwrap())
            .sum::<u32>(),
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUTS_AND_READINGS: [(&str, &str); 21] = [
        ("[9] [oct] [bksp]", "1"),
        ("[9] [/2] [/2]", "2"),
        ("[9] [/2]", "4"),
        ("[9] [oct] [/2]", "5"),
        ("[9] [*9] [bksp]", "8"),
        ("[9]", "9"),
        ("[9] [oct]", "11"),
        ("[9] [oct] [oct]", "13"),
        ("[9] [/2] [*9]", "36"),
        ("[9] [*9] [/2]", "40"),
        ("[9] [9] [/2]", "49"),
        ("[9] [*9]", "81"),
        ("[9] [*9] [1->9]", "89"),
        ("[9] [9]", "99"),
        ("[9] [oct] [9]", "119"),
        ("[9] [*9] [oct]", "121"),
        ("[9] [9] [oct]", "143"),
        ("[9] [*9] [*9]", "729"),
        ("[9] [*9] [9]", "819"),
        ("[9] [9] [*9]", "891"),
        ("[9] [9] [9]", "999"),
    ];

    #[test]
    fn test_example_microwave_readings() {
        for (input, expected) in EXAMPLE_INPUTS_AND_READINGS {
            let buttons = parse(input).unwrap();
            assert_eq!(
                microwave("0".to_string(), &buttons),
                expected,
                "{input} ({buttons:?}) yielded incorrect output",
            );
        }
    }

    #[test]
    fn test_example_all_readings() {
        let buttons = parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        let mut output = brute_force_all_readings(&buttons);
        output.sort();
        let expected = EXAMPLE_INPUTS_AND_READINGS
            .iter()
            .map(|(_, reading)| reading)
            .cloned()
            .sorted()
            .collect::<Vec<_>>();

        assert_eq!(output, expected);
    }
}
