use nom::character::complete::{one_of, u32 as u32_nom};
use nom::combinator::map_res;
use nom::error::ErrorKind;
use nom::multi::many1;
use nom::{IResult, Parser};

#[derive(Debug, Clone)]
pub struct Puzzle {
    pub colors: Vec<u32>,
}

const COLORS: &str = "roygbv";
fn from_char(input: char) -> Result<u32, ErrorKind> {
    COLORS
        .chars()
        .position(|x| x == input)
        .ok_or(ErrorKind::NoneOf)
        .map(|i| i as u32)
}

pub fn from_str(input: &str) -> Puzzle {
    let result: IResult<&str, Vec<u32>> = many1(map_res(one_of("roygbv"), from_char)).parse(input);
    let (rem, colors) = result.unwrap();
    assert_eq!(rem, "\n");
    Puzzle { colors }
}
