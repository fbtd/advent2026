use std::error::Error;
use std::io::{self, Read};

mod puzzle;
use puzzle::PuzzleInput;

fn main() -> Result< (), Box<dyn Error>>{
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let puzzle_input = puzzle::parse(&buffer);
    Ok(())
}
