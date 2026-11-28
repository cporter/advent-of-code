use itertools::Itertools;
use prelude_rs::*;
use regex::Regex;
use std::collections::HashMap;

use petgraph::graph::{NodeIndex, UnGraph};

type Graph = UnGraph<String, i32>;

fn solve(graph: &Graph) -> Option<(i32, i32)> {
    let nodes: Vec<NodeIndex> = graph.node_indices().collect();

    nodes
        .iter()
        .permutations(nodes.len())
        .filter_map(|route| {
            route
                .windows(2)
                .map(|pair| {
                    graph
                        .find_edge(*pair[0], *pair[1])
                        .and_then(|edge| graph.edge_weight(edge))
                        .copied()
                })
                .collect::<Option<Vec<i32>>>()
                .map(|distances| distances.iter().sum())
        })
        .fold(None, |acc, distance| {
            Some(match acc {
                None => (distance, distance),
                Some((min, max)) => (min.min(distance), max.max(distance)),
            })
        })
}

fn main() -> Result<()> {
    let re = Regex::new(r"(\w+) to (\w+) = (\d+)").unwrap();
    let mut graph = Graph::new_undirected();

    let mut nodes: HashMap<String, NodeIndex> = HashMap::new();
    for line in read_stdin()?.lines() {
        let caps = re.captures(line).unwrap();
        let a = &caps[1];
        let b = &caps[2];
        let d: i32 = caps[3].parse()?;

        let a_idx = *nodes
            .entry(a.to_string())
            .or_insert_with(|| graph.add_node(a.to_string()));

        let b_idx = *nodes
            .entry(b.to_string())
            .or_insert_with(|| graph.add_node(b.to_string()));

        graph.add_edge(a_idx, b_idx, d);
    }

    if let Some((p1, p2)) = solve(&graph) {
        println!("part 1: {}", p1);
        println!("part 2: {}", p2);
    }

    Ok(())
}
