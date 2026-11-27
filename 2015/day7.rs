use std::collections::HashMap;

use winnow::{
    ascii::{digit1, space0, space1},
    combinator::{alt, preceded},
    token::take_while,
    ModalResult, Parser,
};

use prelude_rs::*;

#[derive(Debug, Clone)]
enum ShiftOp {
    LShift,
    RShift,
}

#[derive(Debug, Clone)]
enum BitwiseOp {
    And,
    Or,
}

#[derive(Debug, Clone)]
enum Operand {
    Source(String),
    Value(u16),
}

#[derive(Debug, Clone)]
enum Instruction {
    Value(u16),
    Source(String),
    Not(String),
    Shift {
        source: String,
        amount: u16,
        op: ShiftOp,
    },
    Bitwise {
        lhs: Operand,
        rhs: Operand,
        op: BitwiseOp,
    },
}

#[derive(Debug, Clone)]
struct Assignment {
    target: String,
    instruction: Instruction,
}

type Circuit = HashMap<String, Instruction>;

fn target(input: &mut &str) -> ModalResult<String> {
    take_while(1.., 'a'..='z')
        .map(String::from)
        .parse_next(input)
}

fn intval(input: &mut &str) -> ModalResult<u16> {
    digit1.parse_to().parse_next(input)
}

fn sourceval(input: &mut &str) -> ModalResult<Operand> {
    alt((intval.map(Operand::Value), target.map(Operand::Source))).parse_next(input)
}

fn source(input: &mut &str) -> ModalResult<Instruction> {
    alt((
        // NOT TARGET
        preceded(("NOT", space1), target).map(Instruction::Not),
        // SOURCEVAL AND/OR SOURCEVAL
        (
            sourceval,
            preceded(space1, alt(("AND", "OR"))),
            preceded(space1, sourceval),
        )
            .map(|(lhs, op, rhs)| Instruction::Bitwise {
                lhs,
                rhs,
                op: match op {
                    "AND" => BitwiseOp::And,
                    "OR" => BitwiseOp::Or,
                    _ => unreachable!(),
                },
            }),
        // TARGET RSHIFT/LSHIFT INTVAL
        (
            target,
            preceded(space1, alt(("RSHIFT", "LSHIFT"))),
            preceded(space1, intval),
        )
            .map(|(source, op, amount)| Instruction::Shift {
                source,
                amount,
                op: match op {
                    "RSHIFT" => ShiftOp::RShift,
                    "LSHIFT" => ShiftOp::LShift,
                    _ => unreachable!(),
                },
            }),
        // SOURCEVAL
        sourceval.map(|s| match s {
            Operand::Source(s) => Instruction::Source(s),
            Operand::Value(v) => Instruction::Value(v),
        }),
    ))
    .parse_next(input)
}

fn expression(input: &mut &str) -> ModalResult<Assignment> {
    (source, preceded(space0, "->"), preceded(space0, target))
        .map(|(instruction, _, target)| Assignment {
            target,
            instruction,
        })
        .parse_next(input)
}

fn build_circuit() -> Result<Circuit> {
    let input = read_stdin()?;

    input
        .lines()
        .map(|line| {
            expression
                .parse(line)
                .map_err(|e| anyhow::anyhow!("Failed to parse '{}': {}", line, e))
        })
        .map(|result| result.map(|a| (a.target, a.instruction)))
        .collect()
}

type Cache = HashMap<String, u16>;
struct Evaluator {
    circuit: Circuit,
    cache: Cache,
}

impl Evaluator {
    fn new(circuit: Circuit) -> Self {
        Self {
            circuit,
            cache: HashMap::new(),
        }
    }

    fn evaluate_operand(&mut self, operand: &Operand) -> Result<u16> {
        match operand {
            Operand::Value(value) => Ok(*value),
            Operand::Source(source) => self.evaluate(source),
        }
    }

    fn evaluate_instruction(&mut self, instruction: &Instruction) -> Result<u16> {
        match instruction {
            Instruction::Value(value) => Ok(*value),

            Instruction::Source(source) => self.evaluate(source),

            Instruction::Not(source) => Ok(!self.evaluate(source)?),

            Instruction::Shift { source, amount, op } => {
                let value = self.evaluate(source)?;
                let shift = u32::from(*amount);

                match op {
                    ShiftOp::LShift => value.checked_shl(shift).context("Invalid left shift"),

                    ShiftOp::RShift => value.checked_shr(shift).context("Invalid right shift"),
                }
            }

            Instruction::Bitwise { lhs, rhs, op } => {
                let lhs = self.evaluate_operand(lhs)?;
                let rhs = self.evaluate_operand(rhs)?;

                match op {
                    BitwiseOp::And => Ok(lhs & rhs),
                    BitwiseOp::Or => Ok(lhs | rhs),
                }
            }
        }
    }

    fn evaluate(&mut self, target: &str) -> Result<u16> {
        if let Some(value) = self.cache.get(target) {
            return Ok(*value);
        }

        let instruction = self
            .circuit
            .get(target)
            .with_context(|| format!("Unknown target: {}", target))?
            .clone();

        let value = self.evaluate_instruction(&instruction)?;

        self.cache.insert(target.to_string(), value);
        Ok(value)
    }
}

fn main() -> Result<()> {
    let circuit = build_circuit()?;
    let mut evaluator = Evaluator::new(circuit);

    let p1 = evaluator.evaluate("a")?;

    println!("part 1: {}", p1);

    evaluator
        .circuit
        .insert("b".to_string(), Instruction::Value(p1));
    evaluator.cache.clear();

    let p2 = evaluator.evaluate("a")?;

    println!("part 2: {}", p2);

    Ok(())
}
