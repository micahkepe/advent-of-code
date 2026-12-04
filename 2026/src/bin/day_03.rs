use std::path::Path;

fn num_squares_no_rotations(input: &str) -> usize {
    let grid: Vec<Vec<_>> = input
        .trim()
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut count = 0;

    for r in 0..rows {
        for c in 0..cols {
            if !grid[r][c] {
                continue;
            }

            let max_dim = (rows - r).min(cols - c);
            for d in 1..max_dim {
                if grid[r][c + d] && grid[r + d][c] && grid[r + d][c + d] {
                    count += 1
                }
            }
        }
    }

    count
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-03-input.txt");
    let contents = std::fs::read_to_string(path)?;

    // part 1
    let num_squares = num_squares_no_rotations(&contents);
    println!("part 1: {num_squares}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::num_squares_no_rotations;

    #[test]
    fn test_part1_example() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(num_squares_no_rotations(input), 5);

        let input = "#####
#####
#####
#####
#####";
        assert_eq!(num_squares_no_rotations(input), 30);

        let twos = [
            "#..#
.##.
.##.
#..#",
            "#...#
.....
..#.#
.....
#.#.#",
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            ".##..
.##.#
.....
#.##.
..##.",
        ];

        for case in twos {
            assert_eq!(num_squares_no_rotations(case), 2, "case:\n{}", case)
        }
    }

    #[test]
    fn test_part2_example() {
        // TODO: fill me in
    }
}
