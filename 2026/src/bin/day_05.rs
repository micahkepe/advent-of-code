use std::{
    collections::{HashSet, VecDeque},
    path::Path,
};

use anyhow::{Ok, bail};

#[derive(Debug, Hash, PartialEq, Eq)]
enum Op {
    // [A]
    Append(u32),
    // [*A]
    Mult(u32),
    // [/A]
    Div(u32),
    // [A->B]
    Replace { from: u32, to: u32 },
    // [oct]
    Oct,
    // [bksp]
    Bksp,
}

impl Op {
    fn apply(&self, display: &mut String) -> anyhow::Result<()> {
        match self {
            Op::Append(a) => {
                display.push_str(&a.to_string());
                Ok(())
            }
            Op::Mult(a) => {
                let current = display.parse::<u32>()?;
                *display = (current * a).to_string();
                Ok(())
            }
            Op::Div(a) => {
                let current = display.parse::<u32>()?;
                *display = ((current / a) as usize).to_string();
                Ok(())
            }
            Op::Replace { from, to } => {
                *display = display.replace(&from.to_string(), &to.to_string());
                Ok(())
            }
            Op::Oct => {
                let current = display.parse::<u32>()?;
                *display = format!("{current:o}");
                Ok(())
            }
            Op::Bksp => {
                if display.len() <= 1 {
                    bail!("Cannot backspace last digit");
                }
                display.pop();
                Ok(())
            }
        }
    }
}

fn expect_ch(
    input: &mut std::iter::Peekable<std::str::Chars<'_>>,
    expected: char,
) -> anyhow::Result<()> {
    match input.next() {
        Some(c) if c == expected => Ok(()),
        other => bail!("Expected '{expected}', got {other:?}"),
    }
}

fn parse_tok(tok: &str) -> anyhow::Result<Op> {
    let mut input = tok.chars().peekable();
    expect_ch(&mut input, '[')?;
    match input.next() {
        Some('o') => {
            expect_ch(&mut input, 'c')?;
            expect_ch(&mut input, 't')?;
            expect_ch(&mut input, ']')?;
            Ok(Op::Oct)
        }
        Some('b') => {
            expect_ch(&mut input, 'k')?;
            expect_ch(&mut input, 's')?;
            expect_ch(&mut input, 'p')?;
            expect_ch(&mut input, ']')?;
            Ok(Op::Bksp)
        }
        Some('*') => {
            if let Some(d) = input.next()
                && d.is_ascii_digit()
            {
                let a = d.to_digit(10).expect("ASCII digit");
                expect_ch(&mut input, ']')?;
                Ok(Op::Mult(a))
            } else {
                bail!("expected digit after *")
            }
        }
        Some('/') => {
            if let Some(d) = input.next()
                && d.is_ascii_digit()
            {
                let a = d.to_digit(10).expect("ASCII digit");
                expect_ch(&mut input, ']')?;
                Ok(Op::Div(a))
            } else {
                bail!("expected digit after /")
            }
        }
        Some(d) if d.is_ascii_digit() => {
            let a = d.to_digit(10).expect("ASCII digit");
            match input.next() {
                Some(']') => Ok(Op::Append(a)),
                Some('-') => {
                    expect_ch(&mut input, '>')?;
                    let b = match input.next() {
                        Some(d) if d.is_ascii_digit() => {
                            d.to_digit(10).expect("ASCII digit")
                        }
                        other => bail!("b not valid in div: {other:?}"),
                    };
                    expect_ch(&mut input, ']')?;
                    Ok(Op::Replace { from: a, to: b })
                }
                other => bail!("unexpected char: {other:?}"),
            }
        }
        other => bail!("unexpected char: {other:?}"),
    }
}

fn parse(input: &str) -> anyhow::Result<Vec<Op>> {
    let input = input.trim();
    let tokens = input.split(" ");
    let mut out = Vec::new();
    for token in tokens {
        out.push(parse_tok(token)?);
    }
    Ok(out)
}

fn bounded_bfs(
    initial: String,
    ops: &[Op],
    k: usize,
) -> anyhow::Result<HashSet<usize>> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue = VecDeque::new();

    seen.insert(initial.clone());
    queue.push_back((initial, 0));

    while let Some((next, depth)) = queue.pop_front() {
        if depth >= k {
            continue;
        }

        for op in ops {
            let mut display = next.clone();
            if op.apply(&mut display).is_err() {
                continue;
            }
            if seen.insert(display.clone()) {
                queue.push_back((display, depth + 1));
            }
        }
    }
    dbg!(seen.iter().filter(|s| s.is_empty()).collect::<Vec<_>>());
    Ok(seen
        .iter()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<usize>())
        .collect::<Result<HashSet<usize>, _>>()?)
}

fn unbounded_bfs(
    initial: String,
    ops: &[Op],
) -> anyhow::Result<HashSet<usize>> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue = VecDeque::new();

    seen.insert(initial.clone());
    queue.push_back(initial);

    while let Some(current) = queue.pop_front() {
        for op in ops {
            let mut display = current.clone();
            if op.apply(&mut display).is_err() {
                continue;
            }
            if display.len() > 4 {
                continue;
            }
            if seen.insert(display.clone()) {
                queue.push_back(display);
            }
        }
    }

    // dbg!(seen.iter().filter(|s| s.is_empty()).collect::<Vec<_>>());

    Ok(seen
        .iter()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<usize>())
        .collect::<Result<HashSet<usize>, _>>()?)
}
fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-05-input.txt");
    let contents = std::fs::read_to_string(path)?;

    // part 1
    let btns = parse(&contents)?;
    let unique = bounded_bfs("0".to_string(), &btns, 3)?;
    let part1 = unique.iter().sum::<usize>();
    println!("part 1: {part1}");

    // part 2
    let btns = parse(&contents)?;
    let unique = unbounded_bfs("0".to_string(), &btns)?;
    let part2 = unique.iter().sum::<usize>();
    println!("part 2: {part2}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::{bounded_bfs, parse, unbounded_bfs};

    #[test]
    fn test_part1_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let ops = parse(input).unwrap();
        let unique = bounded_bfs("0".to_string(), &ops, 3).unwrap();
        assert_eq!(unique.iter().sum::<usize>(), 4268)
    }

    #[test]
    fn test_part2_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let ops = parse(input).unwrap();
        let unique = unbounded_bfs("0".to_string(), &ops).unwrap();
        assert_eq!(unique.iter().sum::<usize>(), 35332647)
    }
}
