use std::{
    cmp::Ordering,
    collections::{HashSet, VecDeque},
};

use itertools::Itertools;

use crate::prelude::*;

type Graph = crate::map::Map<bool>;

pub fn run(input: String) -> Result<()> {
    let g = Graph::from_data(
        input
            .trim()
            .lines()
            .rev()
            .map(|l| l.trim().chars().map(|v| v == '#').collect::<Vec<_>>())
            .collect::<Vec<Vec<_>>>(),
    )?;

    println!("graph:");
    print_graph(&g);

    let squares = find_straight_squares(&g);
    println!("straight squares: {squares:?}");
    println!("total straight squares: {}", squares.len());
    let squares = find_all_squares(&g);
    println!("all squares: {squares:?}");
    println!("total squares: {}", squares.len());

    Ok(())
}

fn print_graph(g: &Graph) {
    for y in (0..g.dimensions.1).rev() {
        for x in 0..g.dimensions.0 {
            print!(
                "{}",
                if g.get(x, y).copied().unwrap_or_default() {
                    "#"
                } else {
                    "."
                }
            );
        }
        println!();
    }
    println!();
}

// Part 1 implementation:
// x+ y+ tracing scan. If we look up and to the right as we scan each point,
// check to boundaries for (x+i, y), (x, y+i), (x+i, y+i). If all three are
// present, this is a unique square.

fn find_straight_squares(g: &Graph) -> Vec<[(usize, usize); 4]> {
    let mut squares = vec![];
    let (width, height) = g.dimensions;

    for x in 0..width {
        for y in 0..height {
            if !g.get(x, y).cloned().unwrap_or_default() {
                // empty
                continue;
            }

            // square's side length
            for l in 1..std::cmp::min(width - x, height - y) {
                // the squares points, if they're present
                let points = [(x, y), (x + l, y), (x, y + l), (x + l, y + l)];

                if points[1..]
                    .iter()
                    .all(|(xs, ys)| g.get(*xs, *ys).cloned().unwrap_or_default())
                {
                    squares.push(points);
                }
            }
        }
    }

    squares
}

// Finds all slopes between points, pairs them by those slopes, then checks
// if a square is made by each pair of pairs.
fn find_all_squares(g: &Graph) -> Vec<[(usize, usize); 4]> {
    let (width, height) = g.dimensions;
    let mut res = HashSet::new();
    let all_points = (0..height)
        .flat_map(move |y| (0..width).map(move |x| (x, y)))
        .filter(|(x, y)| g.get(*x, *y).copied().unwrap_or_default())
        .collect::<HashSet<_>>();

    let mut by_slope = Vec::<(f64, ((usize, usize), (usize, usize)))>::new();
    for (xi, yi) in &all_points {
        for (xj, yj) in &all_points {
            // we never want to look backwards since we already checked those points
            if (yi < yj && xi < xj) || (yi == yj && xi == xj) {
                continue;
            }
            let (c1, c2) = ((*xi, *yi), (*xj, *yj));
            by_slope.push((slope(&c1, &c2), (c1, c2)));
        }
    }

    by_slope.sort_by(|(s1, _), (s2, _)| {
        if s1 < s2 {
            Ordering::Less
        } else if (s1 - s2).abs() < 0.001 {
            Ordering::Equal
        } else {
            Ordering::Greater
        }
    });
    let slopes = by_slope
        .iter()
        .map(|(slope, _)| slope)
        .cloned()
        .dedup()
        .collect::<Vec<_>>();

    let mut by_slope = by_slope.into_iter().collect::<VecDeque<_>>();

    for (cnt, slope) in slopes.iter().enumerate() {
        println!("{cnt}/{}", slopes.len());
        let mut pairs = vec![];
        while let Some((other, _)) = by_slope.front() {
            if other != slope {
                break;
            }

            pairs.push(by_slope.remove(0).unwrap().1);
        }

        for ((c1, c2), (c3, c4)) in pairs.iter().tuple_combinations::<(_, _)>() {
            let s1 = dist(c1, c2);
            let s2 = dist(c2, c3);
            let s3 = dist(c3, c4);
            let s4 = dist(c4, c1);

            // sides do not equal
            if !close_enough(s1, s2)
                || !close_enough(s2, s3)
                || !close_enough(s3, s4)
                || !close_enough(s4, s1)
            {
                continue;
            }

            let d1 = dist(c1, c3);
            let d2 = dist(c2, c4);

            if !close_enough(d1, d2) {
                continue;
            }

            // ratio of right triangle is sqrt2 * side
            if !close_enough(s1 * 2.0_f64.sqrt(), d1) {
                continue;
            }

            if c1 == c2 || c1 == c3 || c1 == c4 || c2 == c3 || c2 == c4 || c3 == c4 {
                continue;
            }
            let mut points = [*c1, *c2, *c3, *c4];
            points.sort();

            res.insert([points[0], points[1], points[2], points[3]]);
        }
    }

    res.into_iter().collect()
}

#[inline]
fn dist(l: &(usize, usize), r: &(usize, usize)) -> f64 {
    ((l.0 as f64 - r.0 as f64).powi(2) + (l.1 as f64 - r.1 as f64).powi(2)).sqrt()
}

#[inline]
fn slope(l: &(usize, usize), r: &(usize, usize)) -> f64 {
    // so vertical slopes get sorted together, since inf isn't a number and gets counted as "equal"
    if l.0 == r.0 {
        return f64::MAX;
    }

    (l.1 as f64 - r.1 as f64) / (l.0 as f64 - r.0 as f64)
}

#[inline]
fn close_enough(l: f64, r: f64) -> bool {
    (l - r).abs() < 0.001
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(input: &str) -> Graph {
        Graph::from_data(
            input
                .trim()
                .lines()
                .rev()
                .map(|l| l.trim().chars().map(|v| v == '#').collect::<Vec<_>>())
                .collect::<Vec<Vec<_>>>(),
        )
        .unwrap()
    }

    fn print_squares(g: &Graph, points: [(usize, usize); 4]) {
        for y in (0..g.dimensions.1).rev() {
            for x in 0..g.dimensions.0 {
                let Some((idx, _)) = points.iter().find_position(|(xo, yo)| x == *xo && y == *yo)
                else {
                    print!(".");
                    continue;
                };
                print!("{idx}");
            }
            println!("");
        }
        println!("");
    }

    #[test]
    fn test_square() {
        let cases = vec![
            "#...#
.....
.....
.....
#...#",
            ".#...
....#
.....
#....
...#.",
            "..#..
.....
#...#
.....
..#..",
            "....#..
.......
#......
.......
......#
.......
..#....",
        ];

        for c in cases {
            let g = parse(c);
            let squares = find_all_squares(&g);

            println!("squares found:");
            let _ = squares
                .iter()
                .map(|s| {
                    println!("{s:?}:");
                    print_squares(&g, *s);
                })
                .collect::<Vec<_>>();
            assert_eq!(squares.len(), 1, "case:\n{c}\n squares: {squares:?}",);
        }
    }

    #[test]
    fn test_square_five() {
        let cases = vec![
            r"#.###
.##.#
##.##
.#.#.
.##.#",
        ];

        for c in cases {
            let g = parse(c);
            let squares = find_all_squares(&g);

            println!("squares found:");
            let _ = squares
                .iter()
                .map(|s| {
                    println!("{s:?}:");
                    print_squares(&g, *s);
                })
                .collect::<Vec<_>>();
            assert_eq!(squares.len(), 5, "case:\n{c}\n squares: {squares:?}",);
        }
    }

    #[test]
    fn test_zero_cases() {
        let cases = vec![
            r"#.#.
....
.#.#",
        ];

        for c in cases {
            let g = parse(c);
            let squares = find_all_squares(&g);
            assert_eq!(Vec::<[(_, _); 4]>::new(), squares);
        }
    }
}
