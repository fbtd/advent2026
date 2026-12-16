#[derive(Debug, Clone)]
pub struct Puzzle {
    pub lines: Vec<Line>,
}

impl Puzzle {
    pub fn from_str(input: &str) -> Puzzle {
        Puzzle {
            lines: input.lines().map(|line| Line::from_str(line)).collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Line {
    pub chars: Vec<Option<char>>,
}

impl Line {
    pub fn from_str(input: &str) -> Line {
        Line {
            chars: input
                .chars()
                .map(|c| if c == '?' { None } else { Some(c) })
                .collect(),
        }
    }
}
