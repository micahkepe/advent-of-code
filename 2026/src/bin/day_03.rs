use std::{collections::HashSet, path::Path};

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

fn num_squares(input: &str) -> usize {
    // getting fancy with the sparse representation
    let trees: Vec<(isize, isize)> = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars().enumerate().filter_map(move |(c, ch)| {
                (ch == '#').then_some((r as isize, c as isize))
            })
        })
        .collect();

    let tree_set: HashSet<_> = HashSet::from_iter(trees.iter().copied());

    let mut count = 0;

    for (r1, c1) in trees.iter() {
        for (r2, c2) in trees.iter() {
            let (dr, dc) = (r2 - r1, c2 - c1);
            if dr == 0 && dc == 0 {
                continue;
            }

            // check the remaining corners from the perpendicular vector to (dr, dc)
            let p2 = (r1 - dc, c1 + dr);
            let p3 = (r2 - dc, c2 + dr);

            if tree_set.contains(&p2) && tree_set.contains(&p3) {
                count += 1
            }
        }
    }

    count / 4 // over count from each vertex of each square
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-03-input.txt");
    let contents = std::fs::read_to_string(path)?;

    // part 1
    let part1 = num_squares_no_rotations(&contents);
    println!("part 1: {part1}");

    // part 2
    let part2 = num_squares(&contents);
    println!("part 2: {part2}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::{num_squares, num_squares_no_rotations};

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
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(num_squares(input), 196);
    }
}
