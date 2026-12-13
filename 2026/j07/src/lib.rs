mod inputs;

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Instruction {
    Between { l1: String, l2: String },
    Left { l1: String, l2: String },
    From { l: String, d: (i32, i32) },
    Position((i32, i32)),
}

pub fn distance(a: &(i32, i32), b: &(i32, i32)) -> (i32, i32) {
    (b.0 - a.0, b.1 - a.1)
}

pub fn read_pos(p: &str) -> (i32, i32) {
    let pos: Vec<_> = p
        .split(",")
        .map(|pos| pos.parse::<i32>().unwrap())
        .collect();
    (pos[0], pos[1])
}

pub fn read(inputs: &str) -> HashMap<String, Vec<Instruction>> {
    inputs.lines().fold(
        HashMap::<String, Vec<Instruction>>::new(),
        |mut instructions, line| {
            match line {
                line if line.contains("is at") => {
                    let (l, p) = line.split_once(" is at ").unwrap();
                    instructions
                        .entry(l.to_string())
                        .or_default()
                        .push(Instruction::Position(read_pos(p)));
                }
                line if line.contains("from") => {
                    // B is +17,-161 from A
                    let (l, i) = line.split_once(" is ").unwrap();
                    let (d, lf) = i.split_once(" from ").unwrap();
                    let distance = read_pos(d);
                    instructions
                        .entry(l.to_string())
                        .or_default()
                        .push(Instruction::From {
                            l: lf.to_string(),
                            d: distance,
                        });
                    instructions
                        .entry(lf.to_string())
                        .or_default()
                        .push(Instruction::From {
                            l: l.to_string(),
                            d: (-distance.0, -distance.1),
                        });
                }
                line if line.contains("is between") => {
                    // SHOVEL is between F and C
                    let (l, i) = line.split_once(" is between ").unwrap();
                    let (l1, l2) = i.split_once(" and ").unwrap();
                    instructions
                        .entry(l.to_string())
                        .or_default()
                        .push(Instruction::Between {
                            l1: l1.to_string(),
                            l2: l2.to_string(),
                        });
                    instructions
                        .entry(l1.to_string())
                        .or_default()
                        .push(Instruction::Left {
                            l1: l.to_string(),
                            l2: l2.to_string(),
                        });
                    instructions
                        .entry(l2.to_string())
                        .or_default()
                        .push(Instruction::Left {
                            l1: l.to_string(),
                            l2: l1.to_string(),
                        });
                }
                line => todo!("{line}"),
            }
            instructions
        },
    )
}

pub fn find(
    location: &str,
    locations: &mut HashMap<String, Vec<Instruction>>,
    resolving: Vec<String>,
) -> Option<(i32, i32)> {
    println!("resolving {resolving:?}");
    let mut instructions = locations.entry(location.to_string()).or_default().clone();
    instructions.sort_by_key(|v| !matches!(v, Instruction::Position(..)));
    for instruction in instructions {
        let pos = match instruction {
            Instruction::Between {
                l1: location1,
                l2: location2,
            } => {
                if resolving.contains(&location1) || resolving.contains(&location2) {
                    println!("between contains {resolving:?} {location1:?} {location2:?}");
                    None
                } else {
                    let mut new_resolving = resolving.clone();
                    new_resolving.push(location1.clone());
                    let pos1 = find(&location1, locations, new_resolving);
                    new_resolving = resolving.clone();
                    new_resolving.push(location2.clone());
                    let pos2 = find(&location2, locations, new_resolving);
                    if let Some(p1) = pos1
                        && let Some(p2) = pos2
                    {
                        Some(((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2))
                    } else {
                        None
                    }
                }
            }
            Instruction::Left {
                l1: location1,
                l2: location2,
            } => {
                if resolving.contains(&location1) || resolving.contains(&location2) {
                    println!("left contains {resolving:?} {location1:?} {location2:?}");
                    None
                } else {
                    let mut new_resolving = resolving.clone();
                    new_resolving.push(location1.clone());
                    let pos1 = find(&location1, locations, new_resolving);
                    new_resolving = resolving.clone();
                    new_resolving.push(location2.clone());
                    let pos2 = find(&location2, locations, new_resolving);
                    if let Some(p1) = pos1
                        && let Some(p2) = pos2
                    {
                        let distance = distance(&p2, &p1);
                        Some(((p1.0 + distance.0) / 2, (p1.1 + distance.1) / 2))
                    } else {
                        None
                    }
                }
            }
            Instruction::From {
                l: location,
                d: distance,
            } => {
                if resolving.contains(&location) {
                    println!("left contains {resolving:?} {location:?}");
                    None
                } else {
                    let mut new_resolving = resolving.clone();
                    new_resolving.push(location.clone());
                    let pos = find(&location, locations, new_resolving);
                    pos.map(|p| ((p.0 + distance.0), (p.1 + distance.1)))
                }
            }
            Instruction::Position(pos) => Some(pos),
        };
        if pos.is_some() {
            return pos;
        }
    }
    todo!("no instruction for {location}")
}

pub fn find_v2(location: &str, inputs: &str) -> Option<(i32, i32)> {
    Some((0, 0))
}

#[cfg(test)]
mod tests {
    use crate::inputs::EXAMPLE;
    use crate::inputs::INPUTS;

    use super::*;

    #[test]
    fn it_works() {
        let mut instructions: HashMap<String, _> = read(EXAMPLE);
        println!("{instructions:?}");
        assert_eq!(
            find("SHOVEL", &mut instructions, vec!["SHOVEL".to_string()]),
            Some((10185, 13797))
        );
        instructions = read(INPUTS);
        println!("{instructions:?}");
        assert_eq!(
            find("SHOVEL", &mut instructions, vec!["SHOVEL".to_string()]),
            Some((11830, 11144))
        );
    }

    #[test]
    fn it_works_part_2() {
        assert_eq!(find_v2("X", INPUTS), Some((11830, 11144)));
    }
}
