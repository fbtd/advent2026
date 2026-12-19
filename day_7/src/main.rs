use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::io::{self, Read};

use self::puzzle::{Hint, Puzzle};

mod puzzle;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let puzzle = Puzzle::from_str(&buffer);
    // println!("puzzle: {:?}", puzzle);
    println!("part 1: {:?}", solve(puzzle));
    // println!("part 1: {}", part_1);
    Ok(())
}

fn solve(puzzle: Puzzle) -> (i32, i32) {
    // let shovel_i = puzzle.string_to_index["SHOVEL"];
    let shovel_i = puzzle.string_to_index["X"];
    let mut points = puzzle.points.clone();
    let mut i: usize = 0;
    let mut n: usize = 0;
    loop {
        i += 1;
        n += 1;

        if i % points.len() == 0 {
            i = 0;
            n += 1;
        }
        if n > 10_000_000 {
            break;
        }

        if let Some(c) = points[shovel_i].coordinates {
            return c;
        }
        if let Some(c) = points[i].coordinates {
            continue;
        }

        for hint_i in 0..points[i].hints.len() {
            let hint = points[i].hints[hint_i].clone();
            match hint {
                Hint::Distance { id, delta } => {
                    if let Some(c) = points[id].coordinates {
                        points[i].coordinates = Some((c.0 + delta.0, c.1 + delta.1));
                    }
                }
                Hint::Between { id_1, id_2 } => {
                    if let (Some(c_1), Some(c_2)) =
                        (points[id_1].coordinates, points[id_2].coordinates)
                    {
                        points[i].coordinates = Some(((c_1.0 + c_2.0) / 2, (c_1.1 + c_2.1) / 2));
                    }
                }
            }
        }
    }
    (0, 0)
}
