use std::cmp::Ordering;
use std::collections::HashMap;
use std::error::Error;
use std::io::{self, Read};

mod puzzle;
use puzzle::Puzzle;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let puzzle = puzzle::from_str(&buffer);
    // println!("puzzle: {:?}", puzzle);
    let (part_1, part_2) = solve(&puzzle);

    println!("part 1: {}\npart 2: {}", part_1, part_2);
    Ok(())
}

struct Step {
    last_color: u32,
    movement: u32,
}

fn solve(puzzle: &Puzzle) -> (i32, i32) {
    let part_1 = movement(puzzle) as i32;
    let mut sorted_puzzle = puzzle.clone();
    sorted_puzzle.colors.sort_by(|x, y| {
        if *x == 0 {
            Ordering::Less
        } else if *y == 0 {
            Ordering::Greater
        } else {
            y.cmp(x)
        }
    });
    let part_2 = movement(&sorted_puzzle) as i32;
    (part_1, part_2)
}

fn movement(puzzle: &Puzzle) -> u32 {
    let mut step = Step {
        last_color: 0,
        movement: 0,
    };
    puzzle.colors.iter().for_each(|c| {
        if *c == step.last_color {
            step.movement += 6;
        } else if *c > step.last_color {
            step.movement += c - step.last_color;
        } else {
            step.movement += c + 6 - step.last_color;
        }
        step.last_color = *c;
    });
    step.movement
}
