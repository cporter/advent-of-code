use prelude_rs::*;
use serde_json::Value;

#[derive(PartialEq)]
enum IgnoreRed {
    YES,
    NO,
}

fn walk(value: &Value, ignore_red: &IgnoreRed) -> i64 {
    let mut sum: i64 = 0;
    match value {
        Value::Number(n) => sum = n.as_i64().unwrap(),

        Value::Array(arr) => {
            for item in arr {
                sum += walk(item, ignore_red);
            }
        }

        Value::Object(obj) => {
            for (_, value) in obj {
                sum += walk(value, ignore_red);
                if IgnoreRed::YES == *ignore_red {
                    if let Value::String(red) = value {
                        if red == "red" {
                            return 0;
                        }
                    }
                }
            }
        }

        _ => {}
    }
    sum
}

fn main() -> Result<()> {
    let mut part1: i64 = 0;
    let mut part2: i64 = 0;
    for line in read_stdin()?.lines() {
        let json: Value = serde_json::from_str(&line)?;
        part1 += walk(&json, &IgnoreRed::NO);
        part2 += walk(&json, &IgnoreRed::YES);
    }
    println!("part 1: {}", part1);
    println!("part 2: {}", part2);
    Ok(())
}
