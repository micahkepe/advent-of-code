use std::{collections::HashMap, iter::repeat_n, path::Path};

const WAYPOINTS: &str = "roygbv";

fn optimal_program(original: &str) -> String {
    let mut out = String::new();
    let mut counter = HashMap::new();
    for c in original.chars() {
        *counter.entry(c).or_insert(0) += 1
    }

    let mut tack_on = |color: char| {
        out.extend(repeat_n(color, *counter.get(&color).unwrap_or(&0)));
    };

    // bruh.
    tack_on('r');
    tack_on('v');
    tack_on('b');
    tack_on('g');
    tack_on('y');
    tack_on('o');

    out
}

fn traveled_dist(program: &str) -> usize {
    let mut waypoints = WAYPOINTS.chars().cycle();
    let mut curr = waypoints.next().expect("repeats endlessly");
    assert_eq!(curr, 'r');

    let mut dist = 0;

    for color in program.chars() {
        // println!("looking for {color}");
        assert!(WAYPOINTS.contains(color), "invalid next waypoint: {color}");
        let mut has_moved = false;
        while curr != color || !has_moved {
            curr = waypoints.next().expect("repeats endlessly");
            // println!("curr: {curr}");
            // println!("waypoints: {:?}", waypoints);
            dist += 1;
            has_moved = true
        }

        // println!("curr: {curr}, dist: {dist}")
    }

    dist
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-02-input.txt");
    let contents = std::fs::read_to_string(path)?;
    let contents = contents.trim();

    // part 1
    let dist = traveled_dist(contents);
    println!("part 1: {dist}");

    // part 2
    let opt = optimal_program(contents);
    let opt_dist = traveled_dist(&opt);
    println!("part 2: {opt_dist}");

    Ok(())
}

#[cfg(test)]
mod test {
    use crate::{optimal_program, traveled_dist};

    #[test]
    fn test_part1_example() {
        let program = "obbvb";
        let dist = traveled_dist(program);
        assert_eq!(dist, 16)
    }

    #[test]
    fn test_part2_example() {
        let program = "rybryb";
        let program = optimal_program(program);
        println!("optimal: {program}");
        let dist = traveled_dist(&program);
        assert_eq!(dist, 32)
    }
}
