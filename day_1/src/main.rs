use std::collections::HashMap;
use std::error::Error;
use std::io::{self, Read};

mod puzzle;
use puzzle::Puzzle;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let puzzle = puzzle::from_str(&buffer);
    let (part_1, part_2) = solve(&puzzle);

    println!("part 1: {}\npart 2: {}", part_1, part_2);
    Ok(())
}

fn solve(puzzle: &Puzzle) -> (i32, i32) {
    let mut histogram: HashMap<u32, usize> = HashMap::new();
    puzzle.ids.iter().for_each(|id| {
        histogram.entry(*id).and_modify(|e| *e += 1).or_insert(1);
    });
    let mut v: Vec<(u32, usize)> = histogram.iter().map(|(k, v)| (*k, *v)).collect();
    v.sort_by(|x, y| y.1.cmp(&x.1));
    let solution_1 = v[0].0 * v[1].0 * v[2].0;
    v.sort_by(|x, y| x.1.cmp(&y.1));
    let solution_2 = v[0].0 * v[1].0 * v[2].0;
    (solution_1 as i32, solution_2 as i32)
}
