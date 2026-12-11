use itertools::Itertools;
use prelude_rs::*;

fn matches(a: char, b: char) -> bool {
    a == '?' || b == '?' || a == b
}

fn p1_match(a: &String, b: &String) -> bool {
    a.chars().zip(b.chars().cycle()).all(|(x, y)| matches(x, y))
}

fn letter_combinations<'a>(s: &'a String, max_len: usize) -> impl Iterator<Item = String> + 'a {
    (1..=max_len).flat_map(move |len| {
        std::iter::repeat(s.chars())
            .take(len)
            .multi_cartesian_product()
            .map(|chars| chars.into_iter().collect())
    })
}

fn part_one(lines: &Vec<String>) -> usize {
    let roygbv: String = String::from("roygbv");
    let mut ret: usize = 0;
    for line in lines {
        for pat in letter_combinations(&roygbv, line.len()) {
            if p1_match(line, &pat) {
                ret += pat.len();
                break;
            }
        }
    }
    ret
}

fn main() -> Result<()> {
    let lines: Vec<String> = read_stdin()?.lines().map(|s| s.to_string()).collect();
    let part1 = part_one(&lines);

    println!("part 1: {}", part1);
    Ok(())
}
