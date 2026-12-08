use std::{
    collections::{HashMap, HashSet},
    ops::Add,
    path::Path,
    str::FromStr,
};

use anyhow::{Context, bail};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Coord {
    x: isize,
    y: isize,
}

macro_rules! coord {
    ($x:expr, $y:expr) => {
        Coord { x: $x, y: $y }
    };
}

impl Add for Coord {
    type Output = Coord;

    fn add(self, rhs: Self) -> Self::Output {
        coord!(self.x + rhs.x, self.y + rhs.y)
    }
}

impl FromStr for Coord {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(",").context("expected x,y")?;
        Ok(Coord { x: x.parse()?, y: y.parse()? })
    }
}

enum Def {
    At(Coord),
    Offset { d: Coord, from: String },
    Between(String, String),
}

fn midpoint(a: Coord, b: Coord) -> anyhow::Result<Coord> {
    let (sx, sy) = (a.x + b.x, a.y + b.y);
    anyhow::ensure!(sx % 2 == 0 && sy % 2 == 0, "midpoint not on grid");
    Ok(Coord { x: sx / 2, y: sy / 2 })
}

fn parse(input: &str) -> anyhow::Result<HashMap<String, Def>> {
    let mut defs = HashMap::new();
    for line in input.trim().lines() {
        let words: Vec<_> = line.split(" ").collect();
        let (name, def): (&str, Def) = match words.as_slice() {
            [name, "is", "at", xy] => (*name, Def::At(xy.parse()?)),
            [name, "is", "between", a, "and", b] => {
                (*name, Def::Between(a.to_string(), b.to_string()))
            }
            [name, "is", d, "from", from] => {
                (*name, Def::Offset { d: d.parse()?, from: from.to_string() })
            }
            _ => bail!("invalid line: {line}"),
        };
        defs.insert(name.to_string(), def);
    }
    Ok(defs)
}

fn resolve<'a>(
    name: &'a str,
    defs: &'a HashMap<String, Def>,
    memo: &mut HashMap<&'a str, Coord>,
    active: &mut HashSet<&'a str>,
) -> anyhow::Result<Coord> {
    if let Some(&c) = memo.get(name) {
        return Ok(c);
    }
    anyhow::ensure!(active.insert(name), "found cycle through {name}");
    let c =
        match defs.get(name).with_context(|| format!("{name} undefined"))? {
            Def::At(c) => *c,
            Def::Offset { d, from } => resolve(from, defs, memo, active)? + *d,
            Def::Between(a, b) => midpoint(
                resolve(a, defs, memo, active)?,
                resolve(b, defs, memo, active)?,
            )?,
        };
    active.remove(name);
    memo.insert(name, c);
    Ok(c)
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-07-input.txt");
    let contents = std::fs::read_to_string(path)?;

    // part 1
    let defs = parse(&contents)?;
    let shovel =
        resolve("SHOVEL", &defs, &mut HashMap::new(), &mut HashSet::new())?;
    println!("part 1: {},{}", shovel.x, shovel.y);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let defs = parse(input).unwrap();
        let shovel =
            resolve("SHOVEL", &defs, &mut HashMap::new(), &mut HashSet::new())
                .unwrap();
        assert_eq!(shovel, coord!(10185, 13797));
    }

    #[test]
    fn test_part2_example() {
        // TODO: fill me in
    }
}
