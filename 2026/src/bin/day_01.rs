use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use anyhow::Context;

fn sorted_freqs<R>(reader: R) -> anyhow::Result<Vec<(usize, usize)>>
where
    R: BufRead,
{
    let mut freq = HashMap::new();
    let mut lines = reader.lines();

    while let Some(Ok(line)) = lines.next() {
        freq.entry(line.parse::<usize>()?)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut values: Vec<(usize, usize)> = freq.into_iter().collect();
    values.sort_unstable_by_key(|a| a.1); // ascending by count
    Ok(values)
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-01-input.txt");
    let f = File::open(&path)
        .with_context(|| format!("opening path: {}", path.display()))?;
    let reader = BufReader::new(f);

    let sorted: Vec<_> = sorted_freqs(reader)?;

    // part 1
    println!(
        "part 1: {}",
        sorted
            .iter()
            .rev()
            .take(3)
            .map(|&(value, _)| value)
            .product::<usize>()
    );

    // part 2
    println!(
        "part 1: {}",
        sorted.iter().take(3).map(|&(value, _)| value).product::<usize>()
    );

    Ok(())
}

#[cfg(test)]
mod test {
    use std::io::BufReader;

    use crate::sorted_freqs;

    const INPUT: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1_example() {
        let reader = BufReader::new(INPUT.trim().as_bytes());
        let sorted = sorted_freqs(reader).unwrap();
        let top = sorted.iter().rev().take(3).map(|s| s.0);
        assert_eq!(
            top.into_iter().product::<usize>(),
            186276,
            "top: {:?}",
            sorted
        );
    }

    #[test]
    fn test_part2_example() {
        let reader = BufReader::new(INPUT.trim().as_bytes());
        let sorted = sorted_freqs(reader).unwrap();
        let bottom = sorted.iter().take(3).map(|s| s.0);
        assert_eq!(
            bottom.into_iter().product::<usize>(),
            193050,
            "bottom: {:?}",
            sorted
        );
    }
}
