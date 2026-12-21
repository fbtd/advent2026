use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::io::{self, Read};

use self::puzzle::{Hint, Point, Puzzle};

mod puzzle;

fn main() -> Result<(), Box<dyn Error>> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    let mut puzzle = Puzzle::from_str(&buffer);
    chain_distances(&mut puzzle.points);
    // println!("puzzle: {:?}", puzzle);
    println!("part 1: {:?}", solve(puzzle));
    // println!("part 1: {}", part_1);
    Ok(())
}

fn chain_distances(points: &mut Vec<Point>) {
    let mut updated = true;
    while updated {
        updated = false;
        for point_i in 0..points.len() {
            for hint_i in 0..points[point_i].hints.len() {
                for hint_j in 0..points[point_i].hints.len() {
                    if hint_i == hint_j {
                        continue;
                    }
                    let hint_1 = points[point_i].hints[hint_i].clone();
                    let hint_2 = points[point_i].hints[hint_j].clone();

                    if let (
                        Hint::Distance {
                            id: id_1,
                            delta: delta_1,
                        },
                        Hint::Distance {
                            id: id_2,
                            delta: delta_2,
                        },
                    ) = (hint_1, hint_2)
                    {
                        let new_hint_fwd = Hint::Distance {
                            id: id_2,
                            delta: (delta_2.0 - delta_1.0, delta_2.1 - delta_1.1),
                        };
                        let new_hint_rev = Hint::Distance {
                            id: id_1,
                            delta: (delta_1.0 - delta_2.0, delta_1.1 - delta_2.1),
                        };

                        if points[id_1]
                            .hints
                            .iter()
                            .any(|h| *h == new_hint_fwd || *h == new_hint_rev)
                        {
                            continue;
                        }

                        updated = true;
                        points[id_1].hints.push(new_hint_fwd);
                        points[id_2].hints.push(new_hint_rev);
                        // dbg!("new hint", point_i, hint_i, hint_j);
                    }
                }
            }
        }
    }
}

fn solve(puzzle: Puzzle) -> (i32, i32) {
    // let shovel_i = puzzle.string_to_index["SHOVEL"];
    let shovel_i = puzzle.string_to_index["X"];
    let mut points = puzzle.points.clone();
    let mut i: usize = 0;
    let mut n: usize = 0;

    loop {
        i += 1;
        n += 1;

        if i % points.len() == 0 {
            i = 0;
            n += 1;
        }
        if n > 10_000_000 {
            break;
        }

        if let Some(c) = points[shovel_i].coordinates {
            return c;
        }

        // known + between 1 known and 1 unknow
        if let Some(c) = points[i].coordinates {
            for hint_i in 0..points[i].hints.len() {
                let hint = points[i].hints[hint_i].clone();
                match hint {
                    Hint::Between { id_1, id_2 } => {
                        match (points[id_1].coordinates, points[id_2].coordinates) {
                            (Some(c_1), None) => {
                                points[id_2].coordinates = Some((2 * c.0 - c_1.0, 2 * c.1 + c_1.1));
                            }
                            (None, Some(c_2)) => {
                                points[id_1].coordinates = Some((2 * c.0 - c_2.0, 2 * c.1 + c_2.1));
                            }
                            _ => (),
                        }
                    }
                    _ => (),
                }
            }
            continue;
        }

        for hint_i in 0..points[i].hints.len() {
            
            // unknown + distance to a known point
            // -or- unknown + between 2 known points
            let first_hint = points[i].hints[hint_i].clone();
            match first_hint {
                Hint::Distance { id, delta } => {
                    if let Some(c) = points[id].coordinates {
                        points[i].coordinates = Some((c.0 + delta.0, c.1 + delta.1));
                    }
                }
                Hint::Between { id_1, id_2 } => {
                    if let (Some(c_1), Some(c_2)) =
                        (points[id_1].coordinates, points[id_2].coordinates)
                    {
                        points[i].coordinates = Some(((c_1.0 + c_2.0) / 2, (c_1.1 + c_2.1) / 2));
                    }
                }
            }

            for hint_j in 0..points[i].hints.len() {
                if hint_i == hint_j {
                    continue;
                }
                // A B(here) C
                // A known, B and C unknown
                // B is between A and C
                // distance B and C known
                let second_hint = points[i].hints[hint_j].clone();
                match (first_hint.clone(), second_hint) {
                    (Hint::Between { id_1, id_2 }, Hint::Distance { id, delta }) => {
                        if id == id_2 && points[id_2].coordinates.is_none() {
                            if let Some(c_1) = points[id_1].coordinates {
                                points[i].coordinates = Some((c_1.0 + delta.0, c_1.1 + delta.1));
                                dbg!("yay");
                            }
                        }
                        if id == id_1 && points[id_1].coordinates.is_none() {
                            if let Some(c_2) = points[id_2].coordinates {
                                points[i].coordinates = Some((c_2.0 + delta.0, c_2.1 + delta.1));
                                dbg!("yay");
                            }
                        }
                    }
                    _ => (),
                }
            }
        }

        // for point_j in 0..points.len() {
        //     for hint_i in 0..points[i].hints.len() {
        //         for hint_j in 0..points[point_j].hints.len() {
        //             if i == point_j {
        //                 continue;
        //             }
        //             let hint_1 = points[i].hints[hint_i].clone();
        //             let hint_2 = points[point_j].hints[hint_j].clone();
        //             match (hint_1, hint_2) {
        //                 (
        //                     Hint::Between {
        //                         id_1: id_1_1,
        //                         id_2: id_1_2,
        //                     },
        //                     Hint::Between {
        //                         id_1: id_2_1,
        //                         id_2: id_2_2,
        //                     },
        //                 ) => {
        //                     if id_2_1 == i && id_1_2 == point_j {
        //                         dbg!("maybe..");
        //                     }
        //                     if id_2_1 == i && id_1_1 == point_j {
        //                         dbg!("maybe..");
        //                     }
        //                     if id_2_2 == i && id_1_2 == point_j {
        //                         dbg!("maybe..");
        //                     }
        //                     if id_2_2 == i && id_1_1 == point_j {
        //                         dbg!("maybe..");
        //                     }
        //                 }
        //                 _ => (),
        //             }
        //         }
        //     }
        // }
    }
    // dbg!(&points);

    // for point in points.iter() {
    //     if let Some(c) = point.coordinates {
    //         let mut corners = 0;
    //         // let corners = [false, false, false, false];
    //         for point_inner in points.iter() {
    //             if let Some(c_inner) = point_inner.coordinates {
    //                 if (c.0 == c_inner.0 + 1 && c.1 == c_inner.1 + 1)
    //                     || (c.0 == c_inner.0 + 1 && c.1 == c_inner.1 - 1)
    //                     || (c.0 == c_inner.0 - 1 && c.1 == c_inner.1 + 1)
    //                     || (c.0 == c_inner.0 - 1 && c.1 == c_inner.1 - 1)
    //                 {
    //                     corners += 1;
    //                     dbg!(&point_inner);
    //                 }
    //             }
    //         }
    //         if corners == 4 {
    //             dbg!(&point);
    //         }
    //     }
    // }

    // for i in 10000..14000 {
    //     for j in 10000..14000 {
    //         let mut corners = 0;
    //         // let corners = [false, false, false, false];
    //         for point in points.iter() {
    //             if let Some(c) = point.coordinates {
    //                 if (i == c.0 + 1 && j == c.1 + 1)
    //                     || (i == c.0 + 1 && j == c.1 - 1)
    //                     || (i == c.0 - 1 && j == c.1 + 1)
    //                     || (i == c.0 - 1 && j == c.1 - 1)
    //                 {
    //                     corners += 1;
    //                 }
    //             }
    //         }
    //         if corners == 4 {
    //             dbg!(i, j);
    //         }
    //     }
    // }

    // for i in 10000..14000 {
    //     for j in 10000..14000 {
    //         let mut found = false;
    //         for point in points.iter() {
    //             if let Some(c) = point.coordinates {
    //                 if c.0 == i && c.1 == j {
    //                     print!("x");
    //                     found = true;
    //                     break;
    //                 }
    //             }
    //         }
    //         if !found {
    //             print!(".");
    //         }
    //     }
    //     print!("\n");
    // }
    (0, 0)
}
