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
    let mut skewed_squares: usize = 0;
    for i_forest in 1..puzzle.len() - puzzle.width - 1 {
        if i_forest % puzzle.width == 0
            || (i_forest + 1) % puzzle.width == 0
            || i_forest < puzzle.width
            || i_forest > puzzle.len() - puzzle.width
        {
            continue;
        }
        for square_size in 1..min(puzzle.width, puzzle.height) {
            for skew in 0..=square_size {
                if i_forest % puzzle.width + square_size >= puzzle.width
                    || i_forest + square_size * puzzle.width >= puzzle.len()
                {
                    break;
                }
                // dbg!(i_forest, square_size, skew, "-----");
                let first = i_forest + skew - puzzle.width;
                let second = i_forest + square_size + skew * puzzle.width;
                let third = i_forest + square_size - 1 - skew + puzzle.width * square_size;
                let forth = i_forest + (puzzle.width * (square_size - 1)) - 1 - skew * puzzle.width;

                if [first, second, third, forth].iter().all(|i| {
                    if *i >= puzzle.len() {
                        false
                    } else {
                        puzzle.forest[*i]
                    }
                }) {
                    if skew == square_size {
                        squares += 1;
                        // dbg!(
                        //     "square:",
                        //     i_forest,
                        //     square_size,
                        //     skew,
                        //     first,
                        //     second,
                        //     third,
                        //     forth,
                        //     "-----"
                        // );
                    } else {
                        skewed_squares += 1;
                        // dbg!("skew:", i_forest, square_size, skew, "-----");
                    }
                }
            }
        }
    }
    (squares as i32, (squares + skewed_squares) as i32)
}
