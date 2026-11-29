use prelude_rs::*;
use regex::Regex;
use std::cmp::{max, min};

#[derive(Debug)]
struct Speed {
    name: String,
    speed_kms: i32,
    travel: i32,
    wait: i32,
}

// Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds.
fn parse_line(line: &str) -> Result<Speed> {
    let re = Regex::new(
        r"^(\w+) can fly (\d+) km/s for (\d+) seconds, but then must rest for (\d+) seconds.$",
    )?;

    let cap = re.captures(line).context("Could not parse line")?;
    Ok(Speed {
        name: cap[1].to_string(),
        speed_kms: cap[2].parse::<i32>()?,
        travel: cap[3].parse::<i32>()?,
        wait: cap[4].parse::<i32>()?,
    })
}

const P1TIME: i32 = 2503;

fn main() -> Result<()> {
    let mut part1: i32 = 0;

    for line in read_stdin()?.lines() {
        let speed = parse_line(line)?;
        let cycle = speed.travel + speed.wait;
        let cycles = P1TIME / cycle;
        let remainder = min(P1TIME % cycle, speed.travel);
        let distance = cycles * speed.speed_kms * speed.travel + remainder * speed.speed_kms;
        part1 = max(part1, distance);
    }

    println!("part 1: {}", part1);

    Ok(())
}
