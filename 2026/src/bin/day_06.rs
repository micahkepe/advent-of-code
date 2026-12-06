use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::Path,
    str::FromStr,
};

use anyhow::{Result, bail};

#[derive(Debug, Default)]
struct Graph {
    /// ids[i] -> original ID
    ids: Vec<u32>,
    /// index[id] -> index
    index: HashMap<u32, usize>,
    /// adj[ids] -> neighbor indices
    adj: Vec<Vec<usize>>,
}

impl Graph {
    fn insert(&mut self, id: u32) -> usize {
        // Insert w/ interning
        *self.index.entry(id).or_insert_with(|| {
            self.ids.push(id);
            self.adj.push(vec![]);
            self.ids.len() - 1
        })
    }

    fn add_edge(&mut self, u: usize, v: usize) {
        // u -> v
        if !self.adj[u].contains(&v) {
            self.adj[u].push(v);
        }
        // v -> u
        if !self.adj[v].contains(&u) {
            self.adj[v].push(u);
        }
    }
}

impl FromStr for Graph {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut graph = Graph::default();
        for line in s.lines() {
            let Some((node, rest)) = line.split_once("-") else {
                bail!("expected '-' on line")
            };
            let light: u32 = node.parse()?;
            let u = graph.insert(light);
            for nbr in rest.split(",") {
                let v = graph.insert(nbr.parse()?);
                graph.add_edge(u, v);
            }
        }

        Ok(graph)
    }
}

fn bfs(graph: &Graph) -> anyhow::Result<u32> {
    // test invariant that the grid is square
    let n = graph.adj.len().isqrt();
    anyhow::ensure!(n * n == graph.adj.len(), "grid not square");
    anyhow::ensure!(n % 2 == 1, "even N has no single middle");

    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    let mut distances: Vec<Option<usize>> = vec![None; n * n];

    for (idx, list) in graph.adj.iter().enumerate() {
        if list.len() < 4 {
            queue.push_back((idx, 0));
        };
    }

    while let Some((idx, dist)) = queue.pop_front() {
        if visited.insert(idx) {
            distances[idx] = Some(dist);
            for nbr in &graph.adj[idx] {
                queue.push_back((*nbr, dist + 1));
            }
        }
    }

    // Max distance node is the middle
    let i = distances
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.cmp(b.1))
        .expect("invariant means there will be single middle element")
        .0;
    Ok(graph.ids[i])
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-06-input.txt");
    let contents = std::fs::read_to_string(path)?;

    let graph: Graph = Graph::from_str(&contents)?;

    // part 1
    let middle = bfs(&graph).expect("invalid input");
    println!("part 1: {middle}");

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let graph = Graph::from_str(input).unwrap();
        assert_eq!(bfs(&graph).unwrap(), 6)
    }

    #[test]
    fn test_part2_example() {
        // TODO: fill me in
    }
}
