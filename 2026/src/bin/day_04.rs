use std::path::Path;

fn min_instructions(barcode: &str) -> usize {
    assert!(!barcode.is_empty());

    let definite: Vec<_> =
        barcode.chars().enumerate().filter(|(_, ch)| *ch != '?').collect();

    // k is program p's length
    'search: for k in 1..=barcode.len() {
        // Maps from { 0..k } -> seen character
        let mut seen: Vec<Option<char>> = vec![None; k];

        // Let p be the program/ instructions that will be cycled.
        //
        // k is valid iff. for all characters in the barcode, its index in
        // p (given by i mod k) is not already taken by another character.
        for (i, ch) in &definite {
            if *ch != '?' {
                let p_idx = i % k;
                if let Some(should) = seen[p_idx]
                    && should != *ch
                {
                    continue 'search;
                } else {
                    seen[p_idx] = Some(*ch)
                }
            }
        }
        return k;
    }

    // NOTE: unreachable, search will always terminate since program of length
    // len(barcode) is trivially accepted.
    unreachable!("k = len(barcode) is always valid")
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-04-input.txt");
    let contents = std::fs::read_to_string(path)?;

    // part 1
    let part1 =
        contents.trim().lines().fold(0, |sum, l| sum + min_instructions(l));
    println!("part 1: {part1}");

    // part 2
    let big_boi = contents
        .trim()
        .lines()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join("");
    let part2 = min_instructions(&big_boi);
    println!("part 2: {part2}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::min_instructions;

    #[test]
    fn test_part1_example() {
        let barcode = "rgbrgbrgbr";
        assert_eq!(min_instructions(barcode), 3);

        let barcode = "?rv";
        assert_eq!(min_instructions(barcode), 2);

        let barcode = "o??v???y";
        assert_eq!(min_instructions(barcode), 5);

        let barcode = "??bg?v??";
        assert_eq!(min_instructions(barcode), 4);

        let barcode = "??b?????";
        assert_eq!(min_instructions(barcode), 1);

        let barcode = "???";
        assert_eq!(min_instructions(barcode), 1);
    }

    #[test]
    fn test_part2_example() {
        // TODO: fill me in
    }
}
