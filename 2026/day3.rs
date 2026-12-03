use prelude_rs::*;

const TREE: u8 = '#' as u8;

type Forest = Grid<u8>;

fn count_trees(forest: &Forest) -> usize {
    let mut ret: usize = 0;

    for row in 0..forest.rows {
        for col in 0..forest.cols {
            if *forest.uget((row, col)).unwrap() == TREE {
                for i in 1.. {
                    if (row + i) < forest.rows && (col + i) < forest.cols {
                        let cands: [(usize, usize); 3] =
                            [(row, col + i), (row + i, col), (row + i, col + i)];

                        if cands
                            .iter()
                            .all(|coord| *forest.uget(*coord).unwrap() == TREE)
                        {
                            ret += 1;
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }

    ret
}

fn count_rot_trees(forest: &Forest) -> usize {
    let mut ret: usize = 0;

    for row in 0..forest.rows {
        for col in 0..forest.cols {
            'outer: for s in 1.. {
                for t in 0..s {
                    if let (Some(a), Some(b), Some(c), Some(d)) = (
                        forest.uget((row, col + t)),
                        forest.uget((row + t, col + s)),
                        forest.uget((row + s, col + s - t)),
                        forest.uget((row + s - t, col)),
                    ) {
                        if [a, b, c, d].iter().all(|x| **x == TREE) {
                            ret += 1;
                        }
                    } else {
                        break 'outer; // lordy we might as well goto
                    }
                }
            }
        }
    }

    ret
}

fn main() -> Result<()> {
    let grid: Forest = Forest::from_bytes(read_stdin()?.as_str());

    let part1 = count_trees(&grid);
    println!("part 1: {}", part1);

    let part2 = count_rot_trees(&grid);
    println!("part 2: {}", part2);

    Ok(())
}
