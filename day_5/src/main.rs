use std::collections::HashSet;
use std::error::Error;
use std::io::{self, Read};

mod puzzle;
use puzzle::Button;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let buttons = puzzle::buttons_from_str(&buffer);
    println!("puzzle: {:?}", buttons);
    let (part_1, part_2) = solve(&buttons);

    println!("part 1: {}\npart 2: {}", part_1, part_2);
    Ok(())
}

fn solve(buttons: &[Button]) -> (i32, i32) {
    let visited: HashSet<u32> = HashSet::new();

    let mut set: HashSet<u32> = HashSet::new();
    press_button(&mut set, 0, 0, buttons, 3, u32::MAX, visited.clone());
    let part_1: u32 = set.iter().filter(|x| **x != 0u32).sum();

    let mut set: HashSet<u32> = HashSet::new();
    press_button(&mut set, 0, 0, buttons, 13, 9999, visited.clone());
    let part_2: u32 = set.iter().filter(|x| **x != 0u32).sum();
    // dbg!(set);

    (part_1 as i32, part_2 as i32)
}

fn press_button(
    set: &mut HashSet<u32>,
    n_already_pressed: usize,
    displayed: u32,
    buttons: &[Button],
    buttons_to_press: usize,
    max: u32,
    visited: HashSet<u32>,
) {
    // dbg!(displayed, last);
    if n_already_pressed >= buttons_to_press {
        return;
    }

    let n = n_already_pressed + 1;

    // dbg!(displayed, &visited);
    for button in buttons {
        let mut d = match *button {
            Button::Append(v) => displayed * 10 + v,
            Button::Multiply(v) => displayed * v,
            Button::Divide(v) => displayed / v,
            Button::Replace(a, b) => {
                let s = displayed
                    .to_string()
                    .replace(&a.to_string(), &b.to_string());
                s.parse().unwrap()
            }
            Button::Oct => {
                let s = format!("{displayed:o}");
                s.parse().unwrap()
            }
            Button::Bksp => displayed / 10,
        };
        if d > max {
            d = displayed;
        }

        set.insert(d);

        if visited.contains(&d) {
            continue;
        }

        let mut v = visited.clone();
        v.insert(d);
        press_button(set, n, d, buttons, buttons_to_press, max, v);
    }
}
