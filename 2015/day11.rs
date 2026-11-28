use prelude_rs::*;

type Passwd = [u8; 8];

const ZED: u8 = 'z' as u8;
const AAA: u8 = 'a' as u8;

fn increment(input: &Passwd, sindex: usize) -> Passwd {
    let mut chars = input.clone();
    for i in (0..=sindex).rev() {
        if chars[i] == ZED {
            chars[i] = AAA
        } else {
            chars[i] += 1;
            break;
        }
    }
    chars
}

fn has_seq(passwd: &Passwd) -> bool {
    for window in passwd.windows(3) {
        if window[1] == 1 + window[0] && window[2] == 1 + window[1] {
            return true;
        }
    }
    return false;
}

fn has_two_pairs(passwd: &Passwd) -> bool {
    passwd
        .into_iter()
        .chunk_by(|c| *c)
        .into_iter()
        .map(|(c, group)| (c, group.count()))
        .filter(|(_, count)| *count > 1)
        .count()
        > 1
}

const DISALLOWED: [u8; 3] = ['i' as u8, 'j' as u8, 'o' as u8];
fn has_disallowed_letters(passwd: &Passwd) -> bool {
    DISALLOWED.iter().any(|c| passwd.contains(c))
}

fn is_cromulent_password(passwd: &Passwd) -> bool {
    has_seq(passwd) && has_two_pairs(passwd) && !has_disallowed_letters(passwd)
}

fn next_passwd(passwd: Passwd) -> Option<Passwd> {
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
    let passwd0: Passwd = input
        .chars()
        .map(|c| c as u8)
        .collect::<Vec<u8>>()
        .try_into()
        .map_err(|_| anyhow::anyhow!("Password must be exactly 8 characters"))?;

    let passwd1: Passwd =
        next_passwd(passwd0).ok_or_else(|| anyhow::anyhow!("Whoa no next password?"))?;

    println!(
        "part 1: {}",
        passwd1.iter().map(|c| *c as char).collect::<String>()
    );

    let passwd1n: Passwd = increment(&passwd1, 7);

    let passwd2: Passwd =
        next_passwd(passwd1n).ok_or_else(|| anyhow::anyhow!("Again, no net password?"))?;

    println!(
        "part 2: {}",
        passwd2.iter().map(|c| *c as char).collect::<String>()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seq() {
        let mal1: Vec<u8> = "vzbxmlkk".chars().map(|c| c as u8).collect();
        let good1: Vec<u8> = "vzbxklmk".chars().map(|c| c as u8).collect();
        assert_eq!(has_seq(&mal1), false, "should be false: {:?}", mal1);
        assert_eq!(has_seq(&good1), true, "should be true: {:?}", good1);
    }

    #[test]
    fn test_two_pairs() {
        let mal1: Vec<u8> = "vzbxmlkk".chars().map(|c| c as u8).collect();
        let good1: Vec<u8> = "vvzbkklmk".chars().map(|c| c as u8).collect();
        assert_eq!(has_two_pairs(&mal1), false, "should be false: {:?}", mal1);
        assert_eq!(has_two_pairs(&good1), true, "should be true: {:?}", good1);
    }
}
