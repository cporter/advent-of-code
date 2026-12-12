use prelude_rs::*;

#[derive(Debug)]
enum Button {
    Digit(i32),
    Mul(i32),
    Div(i32),
    Xform(String, String),
    Oct,
    Bksp,
}

fn buttons(line: String) -> Vec<Button> {
    let mut ret: Vec<Button> = Vec::new();

    let digit = Regex::new(r"^(\d)$").unwrap();
    let mul = Regex::new(r"^\*(\d)$").unwrap();
    let div = Regex::new(r"^/(\d)$").unwrap();
    let xform = Regex::new(r"^(\d)->(\d)$").unwrap();
    for s in line.split_whitespace() {
        let word = &s[1..s.len() - 1];
        if let Some(caps) = digit.captures(word) {
            let n = caps[1].parse().unwrap();
            ret.push(Button::Digit(n));
        } else if let Some(caps) = mul.captures(word) {
            let n = caps[1].parse().unwrap();
            ret.push(Button::Mul(n));
        } else if let Some(caps) = div.captures(word) {
            let n = caps[1].parse().unwrap();
            ret.push(Button::Div(n));
        } else if let Some(caps) = xform.captures(word) {
            ret.push(Button::Xform(caps[1].to_string(), caps[2].to_string()));
        } else if word == "oct" {
            ret.push(Button::Oct);
        } else if word == "bksp" {
            ret.push(Button::Bksp);
        } else {
            println!("WTF IS {}", s);
        }
    }
    ret
}

fn work(x: i32, b: &Button) -> i32 {
    match b {
        Button::Digit(y) => 10 * x + y,
        Button::Mul(y) => x * y,
        Button::Div(y) => x / y,
        Button::Xform(y, z) => format!("{}", x).replace(y, z).parse::<i32>().unwrap(),
        Button::Oct => format!("{:o}", x).parse::<i32>().unwrap(),
        Button::Bksp => x / 10,
    }
}

fn part_one(bs: &Vec<Button>) -> i32 {
    let mut p1: HashSet<i32> = HashSet::new();

    p1.insert(0);

    for threebuttons in std::iter::repeat(bs.iter())
        .take(3)
        .multi_cartesian_product()
    {
        let mut x: i32 = 0;
        for b in &threebuttons {
            x = work(x, b);
            p1.insert(x);
        }
    }

    p1.iter().sum()
}

fn part_two(bs: &Vec<Button>) -> i32 {
    let mut q: VecDeque<i32> = VecDeque::new();
    let mut seen: HashSet<i32> = HashSet::new();
    q.push_back(0);

    while !q.is_empty() {
        if let Some(x) = q.pop_front() {
            for b in bs {
                let y = work(x, b);
                if y < 10000 && !seen.contains(&y) {
                    seen.insert(y);
                    q.push_back(y);
                }
            }
        }
    }
    seen.iter().sum()
}

fn main() -> Result<()> {
    let bs: Vec<Button> = buttons(read_stdin()?);

    let part1: i32 = part_one(&bs);

    println!("part 1: {}", part1);

    let part2: i32 = part_two(&bs);
    println!("part 2: {}", part2);

    Ok(())
}
