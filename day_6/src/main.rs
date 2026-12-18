use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::io::{self, Read};

mod puzzle;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let lights = puzzle::lights_from_str(&buffer);
    // println!("puzzle: {:?}", lights);
    let part_1 = center(lights.clone());

    let coordinates = get_coordinates(lights.clone(), 1318, 179);
    // dbg!(coordinates);

    println!("part 1: {}", part_1);
    println!("{:?}", coordinates[&2026]);
    Ok(())
}

fn center(mut lights: HashMap<i32, HashSet<i32>>) -> i32 {
    while lights.len() > 1 {
        let mut borderland: HashSet<i32> = HashSet::new();

        // find borders
        for (light, connections) in lights.iter_mut() {
            if connections.len() < 4 {
                borderland.insert(*light);
            }
        }

        // rm connections to borders
        for (_light, connections) in lights.iter_mut() {
            connections.retain(|c| !borderland.contains(&c));
        }

        // rm border
        for border in borderland {
            lights.remove(&border);
        }
    }
    *lights.iter().next().unwrap().0
}

fn get_coordinates(
    mut lights: HashMap<i32, HashSet<i32>>,
    light_00: i32,
    light_01: i32,
) -> HashMap<i32, (i32, i32)> {
    let mut coordinates: HashMap<i32, (i32, i32)> = HashMap::new();
    coordinates.insert(light_00, (0, 0));
    coordinates.insert(light_01, (1, 0));

    // lights.remove(&light_00);
    // for (_light, connections) in lights.iter_mut() {
    //     connections.retain(|c| *c != light_00);
    // }

    let mut last3_h = light_00;
    let mut last2_h = light_00;
    let mut last_h = light_01;

    //                 Right  Up     Left    Down
    let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let mut d = 0;
    // let mut c = (2, 0);
    let mut c = (20 + 2, 26 + 0);

    while let Some(h) = lights
        .iter()
        .filter(|(_k, v)| {
            v.len() <= 3 && v.contains(&last_h) && !v.contains(&last2_h) && !v.contains(&last3_h)
        })
        .min_by(|x, y| y.1.len().cmp(&x.1.len()))
        .and_then(|x| Some(x.0))
        .copied()
    {
        coordinates.insert(h, c); // TODO
        // dbg!(h);

        lights.remove(&last3_h);
        for (_light, connections) in lights.iter_mut() {
            connections.retain(|c| *c != last3_h);
        }

        last3_h = last2_h;
        last2_h = last_h;
        last_h = h;

        dbg!(h, c);
        if lights.get(&h).unwrap().len() == 2 {
            d += 1;
            d %= 4;
        }
        c.0 += directions[d].0;
        c.1 += directions[d].1;
    }

    coordinates
}
