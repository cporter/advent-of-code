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

    fn evaluate(&mut self, target: &str) -> Result<u16> {
        let Self { circuit, cache } = self;

        if let Some(value) = cache.get(target) {
            return Ok(*value);
        }

        let instruction = circuit
            .get(target)
            .with_context(|| format!("Unknown target: {}", target))?;

        let value = Self::evaluate_instruction(instruction, circuit, cache)?;

        cache.insert(target.to_string(), value);

        Ok(value)
    }

    fn evaluate_instruction(
        instruction: &Instruction,
        circuit: &Circuit,
        cache: &mut HashMap<String, u16>,
    ) -> Result<u16> {
        match instruction {
            Instruction::Value(value) => Ok(*value),

            Instruction::Source(source) => Self::evaluate_with(source, circuit, cache),

            Instruction::Not(source) => Ok(!Self::evaluate_with(source, circuit, cache)?),

            Instruction::Shift { source, amount, op } => {
                let value = Self::evaluate_with(source, circuit, cache)?;
                let shift = u32::from(*amount);

                match op {
                    ShiftOp::LShift => value.checked_shl(shift).context("Invalid left shift"),

                    ShiftOp::RShift => value.checked_shr(shift).context("Invalid right shift"),
                }
            }

            Instruction::Bitwise { lhs, rhs, op } => {
                let lhs = Self::evaluate_operand(lhs, circuit, cache)?;
                let rhs = Self::evaluate_operand(rhs, circuit, cache)?;

                match op {
                    BitwiseOp::And => Ok(lhs & rhs),
                    BitwiseOp::Or => Ok(lhs | rhs),
                }
            }
        }
    }

    fn evaluate_operand(
        operand: &Operand,
        circuit: &Circuit,
        cache: &mut HashMap<String, u16>,
    ) -> Result<u16> {
        match operand {
            Operand::Value(value) => Ok(*value),
            Operand::Source(source) => Self::evaluate_with(source, circuit, cache),
        }
    }

    fn evaluate_with(
        target: &str,
        circuit: &Circuit,
        cache: &mut HashMap<String, u16>,
    ) -> Result<u16> {
        if let Some(value) = cache.get(target) {
            return Ok(*value);
        }

        let instruction = circuit
            .get(target)
            .with_context(|| format!("Unknown target: {}", target))?;

        let value = Self::evaluate_instruction(instruction, circuit, cache)?;

        cache.insert(target.to_string(), value);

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
