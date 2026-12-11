use std::str::FromStr;

use itertools::Itertools;

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl FromStr for Color {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        use Color::*;
        Ok(match s.to_lowercase().as_str() {
            "r" => Red,
            "o" => Orange,
            "y" => Yellow,
            "g" => Green,
            "b" => Blue,
            "v" => Violet,
            "?" => Unknown,
            _ => bail!("unknown Waypoint symbol: '{s}'"),
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Hash)]
struct Barcode(Vec<Color>);

impl FromStr for Barcode {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        s.chars()
            .enumerate()
            .map(|(col, c)| {
                Color::from_str(&c.to_string())
                    .with_context(|| format!("failed to parse char '{c}' on col {col}"))
            })
            .collect::<Result<Vec<_>>>()
            .map(Barcode)
    }
}

// multi-line string to line-by-line list of colors
fn parse(input: &str) -> Result<Vec<Barcode>> {
    input
        .trim()
        .lines()
        .enumerate()
        .map(|(linen, line)| {
            Barcode::from_str(line)
                .with_context(|| format!("failed to parse line idx {linen}, '{line}'"))
        })
        .collect()
}

pub fn run(input: String) -> Result<()> {
    let barcodes = parse(&input)?;

    let sum: usize = barcodes
        .iter()
        .map(|bc| {
            sliding_pattern_scan(&bc)
                .map(|v| v.len())
                .unwrap_or_default()
        })
        .sum();
    println!("part 1, min instr sum {sum}");

    let barcode = Barcode::from_str(&input.split("\n").join("")).unwrap();
    let pat = sliding_pattern_scan(&barcode);
    println!(
        "part 2, total length: {}",
        pat.as_ref().map(|v| v.len()).unwrap_or_default(),
    );

    Ok(())
}

// scans for a pattern and returns the minimal pattern which can be used for the provided
// barcode
fn sliding_pattern_scan(barcode: &Barcode) -> Option<Vec<Color>> {
    for len in 1..=barcode.0.len() {
        // println!("{len}");
        let mut pat = barcode.0[0..len].to_vec();
        // println!("\tscanning {:?} for pat {pat:?}", barcode.0[len..].to_vec());
        if scan_for_pattern(&Barcode(barcode.0[len..].to_vec()), &mut pat) {
            return Some(pat);
        }
    }

    None
}

// Like matches, scans for the given pattern in barcode, but as it goes it self-modifies
// the pattern to resolve ?'s.  Returns bool if the potentially modified pattern
// matches.
fn scan_for_pattern(barcode: &Barcode, pat: &mut [Color]) -> bool {
    use Color::*;

    let mut j = 0; // pat
    for i in 0..barcode.0.len() {
        match (barcode.0[i], pat[j]) {
            (Unknown, _) => (), // fine, can be anything
            (bccolor, Unknown) => {
                // pattern must be the barcode color
                pat[j] = bccolor;
            }
            (bccolor, patcolor) if bccolor == patcolor => (),
            (_, _) => {
                // println!(
                //     "\t{:?} at bc idx {i} does not equal pattern {:?} at idx {j}",
                //     bccolor, patcolor,
                // );
                return false;
            }
        }
        j += 1;
        if j >= pat.len() {
            j = 0;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_possible_empty_barcode() {
        assert_eq!(
            sliding_pattern_scan(&Barcode::from_str("").unwrap())
                .map(|v| v.len())
                .unwrap_or_default(),
            0,
        );
    }

    // 1-to-1 instructions to output
    #[test]
    fn test_possible_single_instructions() {
        let cases = [("r", "r"), ("rv", "rv"), ("royv", "royv")];

        for (input, output) in cases {
            let input = Barcode::from_str(input).unwrap();
            let output = Barcode::from_str(output).unwrap().0;

            let res = sliding_pattern_scan(&input);
            assert_eq!(
                res.map(|v| v.len()).unwrap_or_default(),
                output.len(),
                "in barcode {input:?} expected {output:?}",
            );
        }
    }

    #[test]
    fn test_possible_all_wildcards() {
        for input in ["?", "??", "???", "????"] {
            let input = Barcode::from_str(input).unwrap();

            let res = sliding_pattern_scan(&input).map(|v| v.len()).unwrap();
            assert_eq!(res, 1);
        }
    }

    #[test]
    fn test_sliding_pattern_scan() {
        let cases = [
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];

        for (input, expected) in cases {
            let bc = &Barcode::from_str(input).unwrap();
            assert_eq!(
                sliding_pattern_scan(bc).map(|v| v.len()).unwrap(),
                expected,
                "for {input}, min was {:?}",
                sliding_pattern_scan(bc),
            )
        }
    }

    #[test]
    fn test_example_pattern_scan() {
        let input = Barcode::from_str(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        )
        .unwrap();
        let output = Barcode::from_str("rrovbrgogryybvro").unwrap().0;

        assert_eq!(sliding_pattern_scan(&input).unwrap().len(), output.len());
    }
}
