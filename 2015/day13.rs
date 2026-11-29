use itertools::Itertools;
use prelude_rs::*;
use regex::Regex;
use std::cmp::max;
use std::collections::HashMap;

#[derive(Debug)]
struct Score {
    gainer: String,
    gainee: String,
    amount: i32,
}

fn parse_line(line: &str) -> Result<Score> {
    let re =
        Regex::new(r"^(\w+) would (gain|lose) (\d+) happiness units by sitting next to (\w+).$")
            .unwrap();
    let caps = re
        .captures(line)
        .ok_or_else(|| anyhow::anyhow!("Malformed line: {}", line))?;
    let amount: i32 = caps[3].parse::<i32>()? * if caps[2] == *"gain" { 1 } else { -1 };
    Ok(Score {
        gainer: caps[1].to_string(),
        gainee: caps[4].to_string(),
        amount: amount,
    })
}

type SeatMap = HashMap<String, HashMap<String, i32>>;

fn score(order: &Vec<&String>, seatmap: &SeatMap) -> i32 {
    let n = order.len() - 1;

    (0..n)
        .map(|i| (i, 1 + i))
        .chain(std::iter::once((0, n)))
        .flat_map(|(a, b)| [(a, b), (b, a)])
        .filter_map(|(a, b)| {
            let gainer: &String = &order[a];
            let gainee: &String = &order[b];
            seatmap
                .get(gainer)
                .and_then(|inner_map| inner_map.get(gainee))
        })
        .sum()
}

const HOST: &str = "Sir Not Appearing In This List";

fn main() -> Result<()> {
    let mut seating: SeatMap = SeatMap::new();
    for line in read_stdin()?.lines() {
        let score = parse_line(line)?;
        seating
            .entry(score.gainer)
            .or_default()
            .insert(score.gainee, score.amount);
    }
    let folks: Vec<String> = seating.keys().cloned().collect();
    let n = folks.len();
    let mut part1: i32 = 0;

    for perm in folks.iter().permutations(n) {
        let s = score(&perm, &seating);
        part1 = max(s, part1);
    }

    println!("part 1: {}", part1);

    let w_host: Vec<String> = folks
        .iter()
        .cloned()
        .chain(std::iter::once(HOST.to_string()))
        .collect();

    let m = w_host.len();
    let mut part2: i32 = 0;

    for perm in w_host.iter().permutations(m) {
        let s = score(&perm, &seating);
        part2 = max(s, part2);
    }

    println!("part 2: {}", part2);

    Ok(())
}
