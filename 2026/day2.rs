use prelude_rs::*;

const ROYGBV: &str = "roygbv";
const P2ORDER: &str = "rvbgyo";

fn make_ordinals() -> HashMap<char, i32> {
    ROYGBV
        .chars()
        .enumerate()
        .map(|(i, c)| (c, i as i32))
        .collect()
}

fn distance(from: &char, to: &char, ords: &HashMap<char, i32>) -> i32 {
    let of = ords.get(from).unwrap();
    let ot = ords.get(to).unwrap();

    if of < ot {
        ot - of
    } else if of > ot {
        ROYGBV.len() as i32 - distance(to, from, ords)
    } else {
        ROYGBV.len() as i32
    }
}

fn main() -> Result<()> {
    let program = read_stdin()?;
    let ords = make_ordinals();
    let mut current: char = 'r';
    let mut part1: i32 = 0;

    for ch in program.chars() {
        if !ROYGBV.contains(ch) {
            continue;
        }
        part1 += distance(&current, &ch, &ords);
        current = ch;
    }

    let mut counts = HashMap::<char, i32>::new();
    for key in program.chars() {
        *counts.entry(key).or_insert(0) += 1;
    }

    let mut part2: i32 = 0;
    current = 'r';
    for ch in P2ORDER.chars() {
        if let Some(count) = counts.get(&ch) {
            for _ in 0..*count {
                part2 += distance(&current, &ch, &ords);
                current = ch;
            }
        }
    }

    println!("part 1: {}", part1);
    println!("part 2: {}", part2);

    Ok(())
}
