use itertools::Itertools;
use prelude_rs::*;
use regex::Regex;
use std::cmp::max;

fn combinations(n: usize) -> impl Iterator<Item = Vec<i64>> {
    let remaining = 100 - n as i64;

    (0..(remaining + n as i64 - 1))
        .combinations(n - 1)
        .map(move |bars| {
            let mut allocation = Vec::with_capacity(n);
            let mut previous = -1;

            for bar in bars {
                allocation.push(bar - previous - 1);
                previous = bar;
            }

            allocation.push(remaining + n as i64 - 2 - previous);

            allocation.iter_mut().for_each(|x| *x += 1);

            allocation
        })
}

// Sprinkles: capacity 2, durability 0, flavor -2, texture 0, calories 3

type Props = [i64; 5];

fn parse_line(line: &str) -> Result<Props> {
    let re = Regex::new(
        r"^(\w+): capacity (-?\d+), durability (-?\d+), flavor (-?\d+), texture (-?\d+), calories (-?\d+)",
    )?;
    let cap = re.captures(line).context("Could not parse line")?;
    Ok([
        cap[2].parse::<i64>()?,
        cap[3].parse::<i64>()?,
        cap[4].parse::<i64>()?,
        cap[5].parse::<i64>()?,
        cap[6].parse::<i64>()?,
    ])
}

fn scale(n: &i64, props: &Props) -> Props {
    std::array::from_fn(|i| n * props[i])
}

fn score(weights: &Vec<i64>, things: &Vec<Props>) -> (i64, i64) {
    let mut p: Props = [0, 0, 0, 0, 0];
    for i in 0..weights.len() {
        let pp = scale(&weights[i], &things[i]);
        for j in 0..pp.len() {
            p[j] += pp[j];
        }
    }
    for i in 0..p.len() {
        if p[i] < 1 {
            p[i] = 0;
        }
    }
    (p.iter().take(p.len() - 1).product(), p[4])
}

fn main() -> Result<()> {
    let props: Vec<Props> = read_stdin()?
        .lines()
        .map(|l| parse_line(l))
        .collect::<Result<Vec<Props>>>()?;

    let mut part1: i64 = 0;
    let mut part2: i64 = 0;
    for weights in combinations(4) {
        let (s, cals) = score(&weights, &props);
        part1 = max(part1, s);
        if cals == 500 {
            part2 = max(part2, s);
        }
    }

    println!("part 1: {}", part1);
    println!("part 2: {}", part2);

    Ok(())
}
