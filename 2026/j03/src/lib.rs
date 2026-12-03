mod inputs;
use itertools::Itertools;

pub fn read(forest: &str) -> Vec<Vec<usize>> {
    forest
        .lines()
        .map(|r| {
            r.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(|(i, _)| i)
                .collect()
        })
        .collect()
}

pub fn is_squar(r: usize, a: &usize, b: &usize, trees: &Vec<Vec<usize>>) -> usize {
    let distance = b - a;
    if (r + distance < trees.len()
        && trees[r + distance].contains(a)
        && trees[r + distance].contains(b))
    {
        1
    } else {
        0
    }
}

pub fn count_squars(forest: &str) -> usize {
    let line_positions = read(forest);
    println!("{line_positions:?}");
    line_positions
        .clone()
        .iter()
        .enumerate()
        .map(|(r, line)| {
            line.iter()
                .tuple_combinations()
                .map(|(a, b)| is_squar(r, a, b, &line_positions))
                .sum::<usize>()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(count_squars(inputs::EXAMPLE), 1);
        assert_eq!(count_squars(inputs::EXAMPLE5), 5);
        assert_eq!(count_squars(inputs::INPUT), 300);
    }
}
