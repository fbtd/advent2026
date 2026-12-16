use std::cmp::{Ordering, min};
use std::collections::HashMap;
use std::error::Error;
use std::io::{self, Read};

mod puzzle;
use puzzle::Puzzle;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let puzzle = Puzzle::from_str(&buffer);
    // println!("puzzle: {:?}", puzzle);
    let (part_1, part_2) = solve(&puzzle);
    println!("part 1: {}\npart 2: {}", part_1, part_2);
    Ok(())
}

fn solve(puzzle: &Puzzle) -> (i32, i32) {
    let mut squares: usize = 0;
    for i_forest in 0..puzzle.len() - puzzle.width - 1 {
        if !puzzle.forest[i_forest] {
            continue;
        }
        for square_size in 1..min(puzzle.width, puzzle.height) {
            // upper right corner
            let ur = i_forest + square_size;
            if i_forest % puzzle.width > ur % puzzle.width {
                continue;
            }

            // lower left corner
            let ll = i_forest + square_size * puzzle.width;
            if ll >= puzzle.len() {
                continue;
            }

            // lower right corner
            let lr = i_forest + square_size * puzzle.width + square_size;

            if [i_forest, ur, ll, lr].iter().all(|i| puzzle.forest[*i]) {
                squares += 1;
                // println!("{}, {}", i_forest, square_size);
            }
        }
    }
    (squares as i32, 0)
}
