#[derive(Debug, Clone)]
pub struct Puzzle {
    pub width: usize,
    pub height: usize,
    pub forest: Vec<bool>,
}

impl Puzzle {
    pub fn len(&self) -> usize {
        self.width * self.height
    }

    pub fn from_str(input: &str) -> Puzzle {
        let width: usize = input
            .chars()
            .position(|c| c == '\n')
            .expect("input contains a \\n");
        //                                 \n's
        let height: usize = (input.len() - width) / width;
        let forest: Vec<bool> = input
            .chars()
            .filter_map(|c| match c {
                '#' => Some(true),
                '.' => Some(false),
                _ => None,
            })
            .collect();
        Puzzle {
            width,
            height,
            forest,
        }
    }
}
