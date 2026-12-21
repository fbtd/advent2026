use std::collections::{HashMap, HashSet};

use regex::Regex;

impl Puzzle {
    pub fn from_str(input: &str) -> Puzzle {
        let mut index_to_string: HashMap<usize, String> = HashMap::new();
        let mut string_to_index: HashMap<String, usize> = HashMap::new();
        let mut points: Vec<Point> = Vec::new();

        // gather known points
        let re_coordinates = Regex::new(r"(?P<name>\w+) is at (?P<x>\d+),(?P<y>\d+)").unwrap();
        let re_distance =
            Regex::new(r"(?P<name>\w+) is (?P<x>[+-]\d+),(?P<y>[+-]\d+) from (?P<from>\w+)")
                .unwrap();
        let re_between =
            Regex::new(r"(?P<name>\w+) is between (?P<left>\w+) and (?P<right>\w+)").unwrap();
        for line in input.lines() {
            if let Some(caps) = re_coordinates.captures(line) {
                let point = Point {
                    coordinates: Some((caps["x"].parse().unwrap(), caps["y"].parse().unwrap())),
                    hints: Vec::new(),
                };
                points.push(point);
                index_to_string.insert(points.len() - 1, String::from(&caps["name"]));
                string_to_index.insert(String::from(&caps["name"]), points.len() - 1);
            }
        }
        for line in input.lines() {
            if let Some(caps) = re_distance.captures(line) {
                if !string_to_index.contains_key(&caps["name"]) {
                    let point = Point {
                        coordinates: None,
                        hints: Vec::new(),
                    };
                    points.push(point);
                    index_to_string.insert(points.len() - 1, String::from(&caps["name"]));
                    string_to_index.insert(String::from(&caps["name"]), points.len() - 1);
                }
                if !string_to_index.contains_key(&caps["from"]) {
                    let point = Point {
                        coordinates: None,
                        hints: Vec::new(),
                    };
                    points.push(point);
                    index_to_string.insert(points.len() - 1, String::from(&caps["from"]));
                    string_to_index.insert(String::from(&caps["from"]), points.len() - 1);
                }
            }
        }
        for line in input.lines() {
            if let Some(caps) = re_between.captures(line) {
                if !string_to_index.contains_key(&caps["name"]) {
                    let point = Point {
                        coordinates: None,
                        hints: Vec::new(),
                    };
                    points.push(point);
                    index_to_string.insert(points.len() - 1, String::from(&caps["name"]));
                    string_to_index.insert(String::from(&caps["name"]), points.len() - 1);
                }
                if !string_to_index.contains_key(&caps["left"]) {
                    let point = Point {
                        coordinates: None,
                        hints: Vec::new(),
                    };
                    points.push(point);
                    index_to_string.insert(points.len() - 1, String::from(&caps["left"]));
                    string_to_index.insert(String::from(&caps["left"]), points.len() - 1);
                }
                if !string_to_index.contains_key(&caps["right"]) {
                    let point = Point {
                        coordinates: None,
                        hints: Vec::new(),
                    };
                    points.push(point);
                    index_to_string.insert(points.len() - 1, String::from(&caps["right"]));
                    string_to_index.insert(String::from(&caps["right"]), points.len() - 1);
                }
            }
        }

        // dbg!(&string_to_index);
        // gather hints
        for line in input.lines() {
            if let Some(caps) = re_distance.captures(line) {
                let x: i32 = caps["x"].parse().unwrap();
                let y: i32 = caps["y"].parse().unwrap();
                let name = String::from(&caps["name"]);
                let name_i = string_to_index[&name];
                let from = String::from(&caps["from"]);
                let from_i = string_to_index[&from];
                let hint_fwd = Hint::Distance {
                    id: from_i,
                    delta: (x, y),
                };
                let hint_rev = Hint::Distance {
                    id: name_i,
                    delta: (-x, -y),
                };

                points[name_i].hints.push(hint_fwd);
                points[from_i].hints.push(hint_rev);
                continue;
            }
            if let Some(caps) = re_between.captures(line) {
                let name = String::from(&caps["name"]);
                let name_i = string_to_index[&name];
                let left = String::from(&caps["left"]);
                let left_i = string_to_index[&left];
                let right = String::from(&caps["right"]);
                let right_i = string_to_index[&right];
                let hint = Hint::Between {
                    id_1: right_i,
                    id_2: left_i,
                };
                points[name_i].hints.push(hint);
            }
        }

        Puzzle {
            index_to_string,
            string_to_index,
            points,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Puzzle {
    pub index_to_string: HashMap<usize, String>,
    pub string_to_index: HashMap<String, usize>,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone)]
pub struct Point {
    pub coordinates: Option<(i32, i32)>,
    pub hints: Vec<Hint>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Hint {
    Distance { id: usize, delta: (i32, i32) },
    Between { id_1: usize, id_2: usize },
}
