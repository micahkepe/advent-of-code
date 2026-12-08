use std::{path::Path, str::FromStr};

use anyhow::{Context as _, bail};

#[derive(Debug, Clone)]
struct Input {
    seed: String,
    start: usize,
    len: usize,
}

impl FromStr for Input {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.trim().lines();
        let seed = match lines
            .next()
            .context("no seed line")?
            .split_whitespace()
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["Seed:", seed] => seed.to_string(),
            _ => bail!("invalid seed line"),
        };

        let start: usize = match lines
            .next()
            .context("no start line")?
            .split_whitespace()
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["Password", "start:", start] => start.parse()?,
            _ => bail!("invalid start line"),
        };

        let len: usize = match lines
            .next()
            .context("no len line")?
            .split_whitespace()
            .collect::<Vec<_>>()
            .as_slice()
        {
            ["Password", "length:", len] => len.parse()?,
            _ => bail!("invalid length line"),
        };
        Ok(Self { seed, start, len })
    }
}

// Naive solution.
fn crack_naive(input: &Input) -> anyhow::Result<String> {
    let mut res = input.seed.clone();
    let mut step = 1;

    let begin = input.start - 1;
    while res.len() < begin + input.len {
        // println!("Step {step}:");
        // println!("{}", res);
        let append: String =
            res[step - 1..step - 1 + (step)].chars().rev().collect();
        res.push_str(&append);
        // println!("{}", res);
        // println!();
        step += 1;
    }

    Ok(res[begin..begin + input.len].to_string())
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-08-input.txt");
    let contents = std::fs::read_to_string(path)?;
    let input = Input::from_str(&contents)?;

    // part 1
    let password = crack_naive(&input)?;
    println!("part 1: {password}");

    // part 2
    // TODO: there's some pattern here so that you can already know based off
    // the input what the character must be.
    //
    // let mut input = Input::from_str(&contents)?;
    // input.start += 100000000000000;
    // let password = crack_naive(&input)?;
    // println!("part 2: {password}");

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1_example() {
        let input = Input::from_str(INPUT).unwrap();
        assert_eq!(crack_naive(&input).unwrap(), "dceacbed");
    }

    #[test]
    fn test_part2_example() {
        // let mut input = Input::from_str(INPUT).unwrap();
        // input.start += 100000000000000;
        // assert_eq!(crack_naive(&input).unwrap(), "edebcaac");
    }
}
