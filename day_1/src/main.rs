use std::error::Error;
use std::io::{self, Read};

mod puzzle;
use puzzle::Puzzle;

fn main() -> Result< (), Box<dyn Error>>{
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let puzzle = puzzle::from_str(&buffer);
    println!("{:?}", puzzle);
    Ok(())
}
