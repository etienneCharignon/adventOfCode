mod inputs;
use std::collections::HashMap;

pub fn compte(input: &str) -> i32 {
    let comptes = input.split('\n')
        .map(|id| id.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });
    let mut paires: Vec<(i32, i32)> = comptes.into_iter().collect();
    paires.sort_by(|a, b| b.1.cmp(&a.1));
    println!("{paires:?}");
    paires[0].0 * paires[1].0 * paires[2].0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcul_trois_plus_frequents_j1() {
        assert_eq!(compte(inputs::EXEMPLE), 186276);
        assert_eq!(compte(inputs::INPUT), 33712536);
    }
}
