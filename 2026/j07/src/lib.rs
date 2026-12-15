mod inputs;

use std::collections::BTreeMap;
use z3::ast::Real;
use z3::*;

#[derive(Debug, Clone)]
pub enum Instruction {
    Between { l1: String, l2: String },
    From { l: String, d: (i64, i64) },
    Position((i64, i64)),
}

pub fn distance(a: &(i64, i64), b: &(i64, i64)) -> (i64, i64) {
    (b.0 - a.0, b.1 - a.1)
}

pub fn read_pos(p: &str) -> (i64, i64) {
    let pos: Vec<_> = p
        .split(",")
        .map(|pos| pos.parse::<i64>().unwrap())
        .collect();
    (pos[0], pos[1])
}

pub fn read(inputs: &str) -> BTreeMap<String, Vec<Instruction>> {
    inputs.lines().fold(
        BTreeMap::<String, Vec<Instruction>>::new(),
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
                }
                line => todo!("{line}"),
            }
            instructions
        },
    )
}

pub fn find(
    location: &str,
    locations: &mut BTreeMap<String, Vec<Instruction>>,
    resolving: Vec<String>,
) -> Option<(i64, i64)> {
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

pub fn add_variables_coordinates(
    location: &str,
    variables: &mut BTreeMap<String, (Real, Real)>,
    solver: &Solver,
) {
    if !variables.contains_key(location) {
        let coordinates = (
            Real::fresh_const(&format!("{location}.x")),
            Real::fresh_const(&format!("{location}.y")),
        );
        // solver.assert(coodinates.0.gt(0));
        // solver.assert(coodinates.1.gt(0));
        variables.insert(location.to_string(), coordinates);
    }
}

fn between(solver: &Solver, a: &Real, b: &Real, l: &Real) {
    solver.assert((a + b).eq(l + l));
}

pub fn find_v2(location: &str, inputs: &str) -> Vec<Option<(i64, i64)>> {
    let locations: BTreeMap<String, _> = read(inputs);
    let mut variables = BTreeMap::new();
    let solver = Solver::new();
    for (location, instructions) in &locations {
        add_variables_coordinates(location, &mut variables, &solver);
        for instruction in instructions {
            match instruction {
                Instruction::Between {
                    l1: location1,
                    l2: location2,
                } => {
                    add_variables_coordinates(location1, &mut variables, &solver);
                    add_variables_coordinates(location2, &mut variables, &solver);
                }
                Instruction::From { l: location, d: _ } => {
                    add_variables_coordinates(location, &mut variables, &solver);
                }
                Instruction::Position(_) => {}
            }
        }
    }

    for (location, instructions) in &locations {
        let loc = variables.get(location).unwrap();
        for instruction in instructions {
            match instruction {
                Instruction::Between {
                    l1: location1,
                    l2: location2,
                } => {
                    let loc1 = variables.get(location1).unwrap();
                    let loc2 = variables.get(location2).unwrap();
                    between(&solver, &loc1.0, &loc2.0, &loc.0);
                    between(&solver, &loc1.1, &loc2.1, &loc.1);
                }
                Instruction::From {
                    l: location,
                    d: distance,
                } => {
                    let loc1 = variables.get(location).unwrap();
                    solver.assert((&loc1.0 + Real::from_rational(distance.0, 1)).eq(&loc.0));
                    solver.assert((&loc1.1 + Real::from_rational(distance.1, 1)).eq(&loc.1));
                }
                Instruction::Position(pos) => {
                    solver.assert((loc.0).eq(Real::from_rational(pos.0, 1)));
                    solver.assert((loc.1).eq(Real::from_rational(pos.1, 1)));
                }
            }
        }
    }
    // println!("{solver:?}");

    let place = variables.get(location).unwrap();
    solver
        .solutions([&place.0, &place.1], true)
        .take(100)
        .map(|solution| {
            let solution: Vec<Option<_>> = solution.iter().map(Real::as_rational).collect();
            Some((
                solution[0]?.0 / solution[0]?.1,
                solution[1]?.0 / solution[1]?.1,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::inputs::EXAMPLE;
    use crate::inputs::INPUTS;

    use super::*;

    #[test]
    fn it_works() {
        let mut instructions: BTreeMap<String, _> = read(EXAMPLE);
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
    fn it_works_part_2_shovel() {
        assert_eq!(find_v2("SHOVEL", INPUTS), vec![Some((11830, 11144))]);
    }

    #[test]
    fn it_works_part_2() {
        assert_eq!(find_v2("X", INPUTS), vec![Some((12567, 15474))]);
    }
}
