mod inputs;
use std::collections::HashSet;

use itertools::Itertools;

pub fn read(forest: &str) -> Vec<(i32, i32)> {
    forest
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(|(i, _)| (r as i32, i as i32))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}

pub fn dist(a: &(i32, i32), b: &(i32, i32)) -> (i32, i32) {
    (b.0 - a.0, b.1 - a.1)
}

pub fn rotate(d: (i32, i32)) -> (i32, i32) {
    (-d.1, d.0)
}

pub fn add(a: &(i32, i32), b: &(i32, i32)) -> (i32, i32) {
    (a.0 + b.0, a.1 + b.1)
}

pub fn is_squar(
    a: &(i32, i32),
    b: &(i32, i32),
    trees: &HashSet<(i32, i32)>,
) -> Option<Vec<(i32, i32)>> {
    let distance = rotate(dist(a, b));
    // println!("dist = {distance:?}");
    let c = add(a, &distance);
    let d = add(b, &distance);
    if trees.contains(&c) && trees.contains(&d) {
        let mut squar = vec![*a, *b, c, d];
        squar.sort();
        Some(squar)
    } else {
        None
    }
}

pub fn count_squars(forest: &str) -> usize {
    let trees = HashSet::from_iter(read(forest));
    println!("{trees:?}");
    let mut squars = HashSet::new();
    for (a, b) in trees.clone().iter().tuple_combinations() {
        // println!("{a:?},{b:?}");
        match is_squar(a, b, &trees) {
            Some(s) => {
                // println!("trouvé : {s:?}");
                squars.insert(s)
            }
            None => false,
        };
    }
    squars.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(count_squars(inputs::EXAMPLE5), 1);
        println!("next");
        assert_eq!(count_squars(inputs::EXAMPLE1), 1);
        assert_eq!(count_squars(inputs::EXAMPLE), 6);
        assert_eq!(count_squars(inputs::INPUT), 1219);
    }
}
