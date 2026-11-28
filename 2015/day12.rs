use prelude_rs::*;
use serde_json::Value;

#[derive(PartialEq)]
enum IgnoreRed {
    YES,
    NO,
}

fn walk(value: &Value, ignore_red: &IgnoreRed) -> i64 {
    match value {
        Value::Null => 0,

        Value::Bool(_) => 0,

        Value::Number(n) => n.as_i64().unwrap(),

        Value::String(_) => 0,

        Value::Array(arr) => {
            let mut sum: i64 = 0;

            for item in arr {
                sum += walk(item, ignore_red);
            }
            sum
        }

        Value::Object(obj) => {
            let mut sum: i64 = 0;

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
            sum
        }
    }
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
