use prelude_rs::*;
use std::collections::HashMap;

type Counts = HashMap<i32, i32>;

fn main() -> Result<()> {
    let mut counts = Counts::new();
    for line in read_stdin()?.lines() {
        let key: i32 = line.to_string().parse()?;
        *counts.entry(key).or_insert(0) += 1;
    }

    let mut biggest: Vec<_> = counts.iter().collect();

    biggest.sort_by(|a, b| b.1.cmp(a.1));

    let part1: i32 = biggest.iter().take(3).map(|(k, _)| *k).product();

    biggest.reverse();

    let part2: i32 = biggest.iter().take(3).map(|(k, _)| *k).product();

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    Ok(())
}
