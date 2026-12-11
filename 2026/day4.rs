use prelude_rs::*;

fn find_patlen(line: &String) -> usize {
    for n in 1..=line.len() {
        let mut found: HashMap<usize, char> = HashMap::new();
        let mut good: bool = true;
        for (i, c) in line.chars().enumerate() {
            if c != '?' {
                if let Some(o) = found.get(&(i % n)) {
                    if c != *o {
                        good = false;
                        break;
                    }
                } else {
                    found.insert(i % n, c);
                }
            }
        }
        if good {
            return n;
        }
    }
    0
}

fn part_one(lines: &Vec<String>) -> usize {
    lines.iter().map(|x| find_patlen(x)).sum()
}

fn part_two(lines: &Vec<String>) -> usize {
    find_patlen(&lines.join(""))
}

fn main() -> Result<()> {
    let lines: Vec<String> = read_stdin()?.lines().map(|s| s.to_string()).collect();
    let part1 = part_one(&lines);
    println!("part 1: {}", part1);

    let part2 = part_two(&lines);
    println!("part 2: {}", part2);
    Ok(())
}
