mod inputs;

pub fn place_tout(cadeaux: &Vec<Vec<Vec<usize>>>, sapin: &str) -> bool {
    let jetton = sapin.split(": ").collect::<Vec<_>>();
    let taille: Vec<_> = jetton[0]
        .split('x')
        .map(|d| d.parse::<i64>().unwrap())
        .collect();
    let nombre_cadeaux: Vec<_> = jetton[1]
        .split_whitespace()
        .map(|n| n.parse::<i64>().unwrap())
        .collect();
    println!("{taille:?}: {nombre_cadeaux:?}");
    true
}

pub fn compte_cadeaux_tiennent_sous_sapins(inputs_cadeaux: &str, inputs_sapins: &str) -> usize {
    let cadeaux: Vec<_> = inputs_cadeaux
        .split("\n\n")
        .map(|c| {
            let lignes: Vec<_> = c
                .lines()
                .enumerate()
                .filter(|(i, _)| *i > 0)
                .map(|(_, l)| l.chars().collect::<Vec<_>>())
                .collect();
            let mut faces: Vec<_> = vec![];
            faces.push(
                [0; 3]
                    .iter()
                    .enumerate()
                    .map(|(x, _)| {
                        for y in 0..3 {
                            if lignes[y][x] == '#' {
                                return y;
                            }
                        }
                        3
                    })
                    .collect::<Vec<_>>(),
            );
            faces.push(
                [0; 3]
                    .iter()
                    .enumerate()
                    .map(|(y, _)| {
                        for x in 0..3 {
                            if lignes[y][2 - x] == '#' {
                                return x;
                            }
                        }
                        3
                    })
                    .collect::<Vec<_>>(),
            );
            faces.push(
                [0; 3]
                    .iter()
                    .enumerate()
                    .map(|(x, _)| {
                        for y in 0..3 {
                            if lignes[2 - y][x] == '#' {
                                return y;
                            }
                        }
                        3
                    })
                    .collect::<Vec<_>>(),
            );
            faces.push(
                [0; 3]
                    .iter()
                    .enumerate()
                    .map(|(y, _)| {
                        for x in 0..3 {
                            if lignes[y][x] == '#' {
                                return x;
                            }
                        }
                        3
                    })
                    .collect::<Vec<_>>(),
            );
            faces
        })
        .collect();
    println!("{cadeaux:?}");
    inputs_sapins
        .lines()
        .filter(|sapin| place_tout(&cadeaux, sapin))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(
            compte_cadeaux_tiennent_sous_sapins(inputs::EXEMPLE_CADEAUX, inputs::EXEMPLE_SAPINS),
            2
        );
    }
}
