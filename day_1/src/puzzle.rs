use nom::bytes::complete::tag;
use nom::character::complete::u32 as u32_nom;
use nom::multi::separated_list1;
use nom::{IResult, Parser};

#[derive(Debug)]
pub struct Puzzle {
    pub ids: Vec<u32>,
}

pub fn from_str(input: &str) -> Puzzle {
    let result: IResult<&str, Vec<u32>> = separated_list1(tag("\n"), u32_nom).parse(input);
    let (rem, ids) = result.unwrap();
    assert_eq!(rem, "\n");
    Puzzle { ids }
}
