#![expect(unused, reason = "template")]

use std::path::Path;

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-<DAY>-input.txt");
    let _contents = std::fs::read_to_string(path)?;

    Ok(())
}

#[cfg(test)]
mod test {
    #[test]
    fn test_part1_example() {
        // TODO: fill me in
    }

    #[test]
    fn test_part2_example() {
        // TODO: fill me in
    }
}
