use std::{path::Path, str::FromStr};

use anyhow::{Result, bail};

#[derive(Debug)]
enum Predicate {
    Always,
    Gt(i64),
    Lt(i64),
}

impl Predicate {
    #[inline]
    fn eval(&self, acc: i64) -> bool {
        match *self {
            Predicate::Always => true,
            Predicate::Gt(v) => acc > v,
            Predicate::Lt(v) => acc < v,
        }
    }
}

#[derive(Debug)]

enum Instruction {
    AddStore { value: i64, pred: Predicate },
    SubStore { value: i64, pred: Predicate },
}

#[derive(Debug)]
struct Program(Vec<Instruction>);

impl Program {
    fn eval(&self, acc: i64) -> i64 {
        self.0.iter().fold(acc, |acc, instruction| match instruction {
            Instruction::AddStore { value, pred } if pred.eval(acc) => {
                acc + value
            }
            Instruction::SubStore { value, pred } if pred.eval(acc) => {
                value - acc
            }
            _ => acc,
        })
    }
}

impl FromStr for Program {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instructions = s
            .trim()
            .lines()
            .map(|l| {
                let Some(rest) = l.trim().strip_prefix("acc = ") else {
                    bail!("line doesn't start with 'acc = '");
                };
                let rest = rest.split_whitespace().collect::<Vec<_>>();

                // I apologize.
                match rest.as_slice() {
                    [val, "-", "acc"] => Ok(Instruction::SubStore {
                        value: val.parse()?,
                        pred: Predicate::Always,
                    }),
                    [val, "-", "acc", "if", "acc", ">", min] => Ok({
                        Instruction::SubStore {
                            value: val.parse()?,
                            pred: Predicate::Gt(min.parse()?),
                        }
                    }),
                    [val, "-", "acc", "if", "acc", "<", max] => Ok({
                        Instruction::SubStore {
                            value: val.parse()?,
                            pred: Predicate::Lt(max.parse()?),
                        }
                    }),
                    ["acc", "+", val] => Ok(Instruction::AddStore {
                        value: val.parse()?,
                        pred: Predicate::Always,
                    }),
                    ["acc", "+", val, "if", "acc", "<", max] => {
                        Ok(Instruction::AddStore {
                            value: val.parse()?,
                            pred: Predicate::Lt(max.parse()?),
                        })
                    }
                    ["acc", "+", val, "if", "acc", ">", min] => {
                        Ok(Instruction::AddStore {
                            value: val.parse()?,
                            pred: Predicate::Gt(min.parse()?),
                        })
                    }
                    _ => bail!("invalid line: {l}"),
                }
            })
            .collect::<anyhow::Result<_>>()?;
        Ok(Self(instructions))
    }
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-11-input.txt");
    let contents = std::fs::read_to_string(path)?;

    // part 1
    let program: Program = Program::from_str(&contents)?;
    let id = program.eval(2026);
    println!("part 1: {id}");

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359";

    #[test]
    fn test_part1_example() {
        let program: Program = Program::from_str(INPUT).unwrap();
        assert_eq!(program.eval(2026), 3545);
    }

    #[test]
    fn test_part2_example() {
        // TODO: fill me in
    }
}

