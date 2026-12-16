use std::cmp::Ordering;
use std::collections::HashMap;
use std::error::Error;
use std::io::{self, Read};

mod puzzle;
use puzzle::Puzzle;

use self::puzzle::Line;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let puzzle = puzzle::Puzzle::from_str(&buffer);
    // println!("puzzle: {:?}", puzzle);
    let part_1 = solve(&puzzle);

    let puzzle = puzzle::Puzzle::from_str(&buffer.replace("\n", ""));
    let part_2 = solve(&puzzle);

    println!("part 1: {}\npart 2: {}", part_1, part_2);
    Ok(())
}

fn solve(puzzle: &Puzzle) -> i32 {
    let mut part_1 = 0;
    for line in puzzle.lines.iter() {
        'candidate: for candidate_len in 1..=line.chars.len() {
            let mut candidate = Line {
                chars: line.chars[0..candidate_len].iter().copied().collect(),
            };
            let mut i_candidate: usize = 0;
            for i_line in 0..line.chars.len() {
                match (line.chars[i_line], candidate.chars[i_candidate]) {
                    (Some(l), Some(c)) => {
                        if l != c {
                            continue 'candidate;
                        }
                    }
                    (Some(l), None) => candidate.chars[i_candidate] = Some(l),
                    (None, Some(_c)) => (),
                    (None, None) => (),
                }
                i_candidate += 1;
                i_candidate %= candidate_len;
            }
            part_1 += candidate_len;
            // dbg!(candidate_len);
            break;
        }
    }
    part_1 as i32
}
