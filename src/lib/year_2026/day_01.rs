use itertools::Itertools;

use crate::prelude::*;

pub fn run(input: String) -> Result<()> {
    let mut sums = std::collections::HashMap::<i64, usize>::new();

    for line in input.lines() {
        let line = line.trim();
        if line.trim().is_empty() {
            continue;
        }

        *sums
            .entry(
                line.parse::<i64>()
                    .with_context(|| format!("failed to parse '{line}'"))?,
            )
            .or_default() += 1;
    }

    let sorted = sums
        .iter()
        .sorted_by(|(_, lv), (_, rv)| rv.cmp(lv))
        .map(|(k, _)| k)
        .collect::<Vec<&i64>>();

    println!(
        "product of top three: {}",
        sorted.iter().take(3).copied().product::<i64>()
    );
    println!(
        "product of bottom three: {}",
        sorted
            .iter()
            .skip(sorted.len() - 3)
            .take(3)
            .copied()
            .product::<i64>(),
    );
    Ok(())
}
