pub use anyhow::{Context, Result};
pub use itertools::Itertools;
pub use pathfinding::prelude::{astar, bfs, dijkstra}; // <-- Re-export common items
pub use rustc_hash::{FxHashMap, FxHashSet};
use std::io::Read;

pub fn read_stdin() -> Result<String> {
    let mut buf = String::new();
    std::io::stdin()
        .read_to_string(&mut buf)
        .context("failed to read from stdin")?;
    Ok(buf)
}
