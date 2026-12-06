use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::Path,
    str::FromStr,
};

use anyhow::{Context, Result, bail};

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

type Coord = (isize, isize);

#[derive(Debug, Clone, Copy)]
enum Rotation {
    R0,
    R90,
    R180,
    R270,
}

impl Rotation {
    const ALL: [Self; 4] = [Self::R0, Self::R90, Self::R180, Self::R270];
}

#[derive(Debug, Clone, Copy)]
struct Transform {
    shift: Coord,
    rot: Rotation,
    flipped: bool,
}

impl Transform {
    fn orient(&self, (x, y): Coord) -> Coord {
        let x = if self.flipped { -x } else { x };
        match self.rot {
            Rotation::R0 => (x, y),
            Rotation::R90 => (-y, x),
            Rotation::R180 => (-x, -y),
            Rotation::R270 => (y, -x),
        }
    }

    fn apply(&self, p: Coord) -> Coord {
        let (x, y) = self.orient(p);
        (x + self.shift.0, y + self.shift.1)
    }
}

fn bfs_from(graph: &Graph, start: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; graph.adj.len()];
    dist[start] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some(u) = queue.pop_front() {
        for &v in &graph.adj[u] {
            if dist[v] == usize::MAX {
                dist[v] = dist[u] + 1;
                queue.push_back(v);
            }
        }
    }
    dist
}

#[derive(Debug)]
struct Pins {
    pin1: Coord,
    pin2: Coord,
    pin3: Coord,
}

fn grid_coords(graph: &Graph) -> anyhow::Result<Vec<Coord>> {
    let n = graph.adj.len().isqrt();
    anyhow::ensure!(n * n == graph.adj.len(), "grid not square");

    let corners: Vec<usize> =
        (0..graph.adj.len()).filter(|&i| graph.adj[i].len() == 2).collect();
    anyhow::ensure!(corners.len() == 4, "expected 4 corners");

    let d1 = bfs_from(graph, corners[0]);
    let c_prime = *corners
        .iter()
        .find(|&&k| d1[k] == n - 1)
        .context("no adjacent corner")?;
    let d2 = bfs_from(graph, c_prime);
    Ok((0..graph.adj.len())
        .map(|i| {
            let x = (d1[i] + n - 1 - d2[i]) / 2;
            let y = d1[i] - x;
            (x as isize, y as isize)
        })
        .collect())
}

fn pinned_coords(
    graph: &Graph,
    pins: Pins,
) -> anyhow::Result<HashMap<u32, Coord>> {
    let grid = grid_coords(graph)?;

    let slot = |id: u32| {
        graph.index.get(&id).copied().with_context(|| format!("no light {id}"))
    };
    let (g1, g2, g3) = (grid[slot(1)?], grid[slot(2)?], grid[slot(3)?]);
    let mut found = None;
    // This is pretty dumb brute force, could generalize for arbitrary affine transforms.
    for flipped in [false, true] {
        for rot in Rotation::ALL {
            let mut t = Transform { shift: (0, 0), rot, flipped };
            let o1 = t.orient(g1);
            t.shift = (pins.pin1.0 - o1.0, pins.pin1.1 - o1.1);
            if t.apply(g2) == pins.pin2 && t.apply(g3) == pins.pin3 {
                anyhow::ensure!(
                    found.is_none(),
                    "ambiguous, pins seem collinear"
                );
                found = Some(t)
            }
        }
    }
    let t = found.context("no 90 degree orientation fits oops")?;
    Ok(grid
        .iter()
        .enumerate()
        .map(|(i, &g)| (graph.ids[i], t.apply(g)))
        .collect())
}

fn main() -> anyhow::Result<()> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("data/day-06-input.txt");
    let contents = std::fs::read_to_string(path)?;

    let graph: Graph = Graph::from_str(&contents)?;

    // part 1
    let middle = bfs(&graph).expect("invalid input");
    println!("part 1: {middle}");

    // part 2
    let pins = Pins { pin1: (47, 30), pin2: (29, 59), pin3: (56, 35) };
    let placed = pinned_coords(&graph, pins).unwrap();
    let coord = placed.get(&2026).expect("2026 in input");
    println!("part 2: {},{}", coord.0, coord.1);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    #[test]
    fn test_part1_example() {
        let graph = Graph::from_str(INPUT).unwrap();
        assert_eq!(bfs(&graph).unwrap(), 6)
    }

    #[test]
    fn test_part2_example() {
        let graph = Graph::from_str(INPUT).unwrap();
        let pins = Pins { pin1: (11, 20), pin2: (10, 22), pin3: (12, 20) };
        let placed = pinned_coords(&graph, pins).unwrap();
        assert_eq!(*placed.get(&7).unwrap(), (12, 22));
    }
}
