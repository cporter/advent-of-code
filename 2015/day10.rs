use itertools::Itertools;
use prelude_rs::*;

fn expando(input: String) -> String {
    let mut ret = String::with_capacity(2 * input.len());
    for (c, group) in input.chars().chunk_by(|c| *c).into_iter() {
        ret.push_str(&group.count().to_string());
        ret.push(c);
    }
    ret
}

fn main() -> Result<()> {
    let mut input: String = read_stdin()?
        .lines()
        .map(String::from)
        .next()
        .ok_or_else(|| anyhow::anyhow!("No input lines"))?;
    for _ in 0..40 {
        input = expando(input);
    }
    println!("part 1: {}", input.len());
    for _ in 0..10 {
        input = expando(input);
    }
    println!("part 2: {}", input.len());
    Ok(())
}
