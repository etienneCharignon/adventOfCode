mod inputs;

use std::collections::HashMap;

#[derive(Debug)]
pub enum Instruction {
    Between { l1: String, l2: String },
    From { l: String, d: (i32, i32) },
    Position((i32, i32)),
}

pub fn read_pos(p: &str) -> (i32, i32) {
    let pos: Vec<_> = p
        .split(",")
        .map(|pos| pos.parse::<i32>().unwrap())
        .collect();
    (pos[0], pos[1])
}

pub fn read(inputs: &str) -> HashMap<String, Instruction> {
    inputs.lines().fold(
        HashMap::<String, Instruction>::new(),
        |mut instructions, line| {
            match line {
                line if line.contains("is at") => {
                    let (l, p) = line.split_once(" is at ").unwrap();
                    instructions.insert(l.to_string(), Instruction::Position(read_pos(p)));
                }
                line if line.contains("from") => {
                    // B is +17,-161 from A
                    let (l, i) = line.split_once(" is ").unwrap();
                    let (d, lf) = i.split_once(" from ").unwrap();
                    instructions.insert(
                        l.to_string(),
                        Instruction::From {
                            l: lf.to_string(),
                            d: read_pos(d),
                        },
                    );
                }
                line => {
                    // SHOVEL is between F and C
                    let (l, i) = line.split_once(" is between ").unwrap();
                    let (l1, l2) = i.split_once(" and ").unwrap();
                    instructions.insert(
                        l.to_string(),
                        Instruction::Between {
                            l1: l1.to_string(),
                            l2: l2.to_string(),
                        },
                    );
                }
            }
            instructions
        },
    )
}

pub fn find(location: &str, instructions: &HashMap<String, Instruction>) -> (i32, i32) {
    match instructions.get(location) {
        Some(Instruction::Between {
            l1: location1,
            l2: location2,
        }) => {
            let p1 = find(&location1, instructions);
            let p2 = find(&location2, instructions);
            ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2)
        }
        Some(Instruction::From {
            l: location,
            d: dispance,
        }) => {
            let p = find(&location, instructions);
            ((p.0 + dispance.0), (p.1 + dispance.1))
        }
        Some(Instruction::Position(pos)) => *pos,
        None => todo!("{location}"),
    }
}

pub fn find_showel(inputs: &str) -> (i32, i32) {
    let instructions: HashMap<String, Instruction> = read(inputs);
    println!("{instructions:?}");
    find("SHOVEL", &instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(find_showel(inputs::EXAMPLE), (10185, 13797));
        assert_eq!(find_showel(inputs::INPUTS), (11830, 11144));
    }
}
