use std::collections::{HashMap, HashSet};

use nom::branch::alt;
use nom::bytes::complete::{is_not, tag, take};
use nom::character::complete::{char, i32 as i32_nom};
use nom::multi::{many1, separated_list1};
use nom::sequence::{delimited, terminated};
use nom::{
    Err as NomErr,
    error::{Error as NomError, ErrorKind},
};
use nom::{IResult, Parser};

pub fn lights_from_str(input: &str) -> HashMap<i32, HashSet<i32>> {
    let mut lights: HashMap<i32, HashSet<i32>> = HashMap::new();

    let result: IResult<&str, Vec<&str>> = many1(terminated(is_not("\n"), char('\n'))).parse(input);
    let (rem, lines) = result.unwrap();
    assert_eq!(rem, "");

    for line in lines {
        let result: IResult<&str, i32> = i32_nom.parse(line);
        let (rem, light) = result.unwrap();
        lights.entry(light).or_insert(HashSet::<i32>::new());

        let result: IResult<&str, _> = char('-').parse(rem);
        let (rem, _) = result.unwrap();

        let result: IResult<&str, Vec<i32>> = separated_list1(char(','), i32_nom).parse(rem);
        let (rem, connections) = result.unwrap();
        for connection in connections {
            lights.entry(light).and_modify(|e| _ = e.insert(connection));
            lights
                .entry(connection)
                .or_insert(HashSet::<i32>::new())
                .insert(light);
        }

        assert_eq!(rem, "");
    }
    lights
}

#[derive(Debug, Clone)]
pub enum Light {}
