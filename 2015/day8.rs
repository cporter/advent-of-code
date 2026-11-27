use prelude_rs::*;

use winnow::{
    combinator::{alt, delimited, repeat},
    token::{any, take_while},
    ModalResult, Parser,
};

fn letter(input: &mut &str) -> ModalResult<char> {
    alt((
        // \xNN (exactly two hex digits)
        ("\\x", take_while(2..=2, |c: char| c.is_ascii_hexdigit()))
            .map(|(_, hex): (&str, &str)| char::from(u8::from_str_radix(hex, 16).unwrap())),
        // \\ or \"
        alt(("\\\\", "\\\"")).map(|s: &str| s.chars().nth(1).unwrap()),
        // Ordinary ASCII character
        any.verify(|c: &char| c.is_ascii() && *c != '"' && *c != '\\'),
    ))
    .parse_next(input)
}

fn parse_string(input: &mut &str) -> ModalResult<String> {
    delimited('"', repeat(0.., letter), '"')
        .map(|chars: Vec<char>| chars.into_iter().collect())
        .parse_next(input)
}

fn encode(input: &str) -> String {
    let mut result = String::new();
    result.push('"');

    for c in input.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            _ => result.push(c),
        }
    }
    result.push('"');

    result
}

fn main() -> Result<()> {
    let lines: Vec<String> = read_stdin()?.lines().map(String::from).collect();
    let parsed: Vec<String> = lines
        .iter()
        .map(|s| parse_string.parse(s.as_str()).unwrap())
        .collect();
    let encoded: Vec<String> = lines.iter().map(|s| encode(s.as_str())).collect();
    let total_length: usize = lines.iter().map(|s| s.chars().count()).sum();
    let parsed_length: usize = parsed.iter().map(|s| s.chars().count()).sum();
    let encoded_length: usize = encoded.iter().map(|s| s.chars().count()).sum();

    println!("part 1: {}", total_length - parsed_length);
    println!("part 2: {}", encoded_length - total_length);

    Ok(())
}
