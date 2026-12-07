use std::{cmp::Ordering, collections::HashMap};

use crate::prelude::*;

#[repr(usize)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

const MAX_WAYPOINT: usize = 6;

impl Waypoint {
    fn distance(self, other: Waypoint) -> usize {
        let (left, right) = (self as usize, other as usize);
        match left.cmp(&right) {
            Ordering::Equal => 6,
            Ordering::Less => right - left,
            // the distance between the two comes out of a full loop
            Ordering::Greater => 6 - (left - right),
        }
    }

    // returns the most distant waypoints from this one with the largest ones first.
    fn most_distant(&self) -> impl Iterator<Item = Waypoint> + '_ {
        (0..MAX_WAYPOINT)
            .into_iter()
            .map(|val| {
                (*self as usize)
                    .checked_sub(val)
                    .unwrap_or_else(|| MAX_WAYPOINT - (val - *self as usize))
                    % MAX_WAYPOINT
            })
            .map(|val| unsafe { std::mem::transmute::<_, Waypoint>(val) })
    }
}

impl std::str::FromStr for Waypoint {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        use Waypoint::*;
        Ok(match s.to_lowercase().as_str() {
            "r" => Red,
            "o" => Orange,
            "y" => Yellow,
            "g" => Green,
            "b" => Blue,
            "v" => Violet,
            _ => bail!("unknown Waypoint symbol: '{s}'"),
        })
    }
}

pub fn run(input: String) -> Result<()> {
    let program = input
        .trim()
        .split("")
        .filter(|c| !c.is_empty())
        .enumerate()
        .map(|(i, c)| {
            Waypoint::from_str(c).with_context(|| format!("failed to parse char '{c}' at {i}"))
        })
        .collect::<Result<Vec<_>>>()?;

    let pt1 = solve_pt1(&program)?;
    println!("total distance, part 1: {pt1}");

    let pt2 = solve_pt2(&program)?;
    println!("total distance, part 2: {pt2}");

    Ok(())
}

// returnms the distance traveled following these waypoints.
fn solve_pt1(program: &[Waypoint]) -> Result<usize> {
    let mut distance = 0;
    let mut pos = Waypoint::Red;

    for next in program {
        let delta = pos.distance(*next);
        distance += delta;
        // println!("{pos:?} => {next:?} = {delta}, total {distance}");
        pos = *next;
    }

    Ok(distance)
}

// It's visually easier to define a custom sorting and then call solve_pt1
// on the sorted, maximally distant waypoints. It's logically simpler
// to evaluate these as what they are: up to 6 transitions between colors,
// and then each of those colors has a grand product s they visit themselves.
fn solve_pt2(program: &[Waypoint]) -> Result<usize> {
    let mut totals =
        program
            .iter()
            .copied()
            .fold(HashMap::<_, usize>::with_capacity(6), |mut acc, l| {
                *acc.entry(l).or_default() += 1;
                acc
            });
    let mut pos = Waypoint::Red;
    let mut sum = 0;

    while !totals.is_empty() {
        for kind in pos.most_distant().collect::<Vec<_>>() {
            // println!("{pos:?}: {kind:?}");
            if let Some(cnt) = totals.remove(&kind) {
                // transition from one color to another adds the color's self-loops
                // less the transition
                if pos != kind {
                    sum += pos.distance(kind) + kind.distance(kind) * (cnt - 1);
                    pos = kind;
                    break;
                } else {
                    sum += cnt * pos.distance(kind);
                }
            }
        }
    }

    Ok(sum)
}
