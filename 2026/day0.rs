use prelude_rs::*;

fn part1(input: &str) -> usize {
    input.lines().count()
}

fn main() -> Result<()> {
    let input = read_stdin()?;
    println!("Part 1: {}", part1(&input));
    Ok(())
}
