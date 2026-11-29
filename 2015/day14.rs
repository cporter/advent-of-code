use prelude_rs::*;
use regex::Regex;
use std::cmp::{max, min};

#[derive(Debug)]
struct Speed {
    name: String,
    speed_kms: i32,
    travel: i32,
    wait: i32,
    current: i32,
    wins: i32,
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
        current: 0,
        wins: 0,
    })
}

const P1TIME: i32 = 2503;

fn eval(speed: &Speed, d: i32) -> i32 {
    let cycle = speed.travel + speed.wait;
    let cycles = d / cycle;
    let remainder = min(d % cycle, speed.travel);
    cycles * speed.speed_kms * speed.travel + remainder * speed.speed_kms
}

fn main() -> Result<()> {
    let mut part1: i32 = 0;

    let mut deer: Vec<Speed> = read_stdin()?
        .lines()
        .filter_map(|line| parse_line(line).ok())
        .collect();

    for i in 1..=P1TIME {
        for speed in &mut deer {
            speed.current = eval(&speed, i);
            part1 = max(part1, speed.current);
        }
        let current_winner = deer.iter().map(|s| s.current).max().unwrap();
        for speed in &mut deer {
            if speed.current == current_winner {
                speed.wins += 1;
            }
        }
    }

    println!("part 1: {}", part1);

    let part2: i32 = deer.iter().map(|s| s.wins).max().unwrap();

    println!("part 2: {}", part2);

    Ok(())
}
