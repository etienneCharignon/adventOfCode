mod inputs;
use std::collections::HashMap;

pub fn compte(input: &str) -> i32 {
    let comptes = input.split('\n')
        .map(|id| id.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut acc, c| {
            *acc.entry(c).or_insert(0) += 1;
            acc
        },
    );
    let mut paires: Vec<(i32, i32)> = comptes.into_iter().collect();
    paires.sort_by_key(|a| a.1);
    println!("{paires:?}");
    paires.iter().take(3).map(|p| p.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcul_trois_plus_frequents_j1() {
        assert_eq!(compte(inputs::EXEMPLE), 193050);
        assert_eq!(compte(inputs::INPUT), 39373224);
    }
}
