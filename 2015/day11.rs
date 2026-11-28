use prelude_rs::*;

fn increment(input: &Vec<char>, sindex: usize) -> Vec<char> {
    let mut chars = input.clone();
    for i in (0..=sindex).rev() {
        if chars[i] == 'z' {
            chars[i] = 'a'
        } else {
            chars[i] = (chars[i] as u8 + 1) as char;
            break;
        }
    }
    chars
}

fn has_seq(chars: &Vec<char>) -> bool {
    for window in chars.windows(3) {
        if window[1] as u8 == 1 + (window[0] as u8) && window[2] as u8 == 1 + (window[1] as u8) {
            return true;
        }
    }
    return false;
}

fn has_two_pairs(chars: &Vec<char>) -> bool {
    let pairs: Vec<char> = chars
        .into_iter()
        .chunk_by(|c| *c)
        .into_iter()
        .map(|(c, group)| (c, group.count()))
        .filter(|(_, count)| *count > 1)
        .map(|(c, _)| *c)
        .collect();
    pairs.len() > 1
}

const DISALLOWED: [char; 3] = ['i', 'j', 'o'];
fn has_disallowed_letters(chars: &Vec<char>) -> bool {
    DISALLOWED.iter().any(|c| chars.contains(c))
}

fn is_cromulent_password(passwd: &Vec<char>) -> bool {
    has_seq(passwd) && has_two_pairs(passwd) && !has_disallowed_letters(passwd)
}

fn next_passwd(passwd: Vec<char>) -> Option<Vec<char>> {
    return std::iter::successors(Some(passwd), |x| Some(increment(x, 7)))
        .filter(|p| is_cromulent_password(p))
        .next();
}

fn main() -> Result<()> {
    let input: String = read_stdin()?
        .lines()
        .map(String::from)
        .next()
        .ok_or_else(|| anyhow::anyhow!("No input lines"))?;
    let passwd0: Vec<char> = input.chars().collect();

    let passwd1: Vec<char> =
        next_passwd(passwd0).ok_or_else(|| anyhow::anyhow!("Whoa no next password?"))?;

    println!("part 1: {}", passwd1.iter().collect::<String>());

    let passwd1n: Vec<char> = increment(&passwd1, 7);

    let passwd2: Vec<char> =
        next_passwd(passwd1n).ok_or_else(|| anyhow::anyhow!("Again, no net password?"))?;

    println!("part 2: {}", passwd2.iter().collect::<String>());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seq() {
        let mal1: Vec<char> = "vzbxmlkk".chars().collect();
        let good1: Vec<char> = "vzbxklmk".chars().collect();
        assert_eq!(has_seq(&mal1), false, "should be false: {:?}", mal1);
        assert_eq!(has_seq(&good1), true, "should be true: {:?}", good1);
    }

    #[test]
    fn test_two_pairs() {
        let mal1: Vec<char> = "vzbxmlkk".chars().collect();
        let good1: Vec<char> = "vvzbkklmk".chars().collect();
        assert_eq!(has_two_pairs(&mal1), false, "should be false: {:?}", mal1);
        assert_eq!(has_two_pairs(&good1), true, "should be true: {:?}", good1);
    }
}
