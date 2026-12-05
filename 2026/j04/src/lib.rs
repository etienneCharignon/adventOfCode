mod inputs;
use itertools::Itertools;

pub fn matches(instructions: &[char], barcode: &[char]) -> bool {
    let mut i: usize = 0;
    let mut j: usize = 0;
    let sizei = instructions.len();
    let sizeb = barcode.len();
    while j < sizeb {
        if barcode[j] != '?' && instructions[i] != barcode[j] {
            return false;
        }
        i = (i + 1) % sizei;
        j += 1;
    }
    true
}

pub fn find_instructions(possibles: &[char], barcode: &[char]) -> Vec<char> {
    for n in 1..=barcode.len() {
        for candidate in std::iter::repeat_n(possibles.to_vec(), n).multi_cartesian_product() {
            // println!("{candidate:?}");
            if matches(&candidate, barcode) {
                return candidate.to_vec();
            }
        }
    }
    panic!("aucune instruction trouvée pour {barcode:?}");
}

pub fn count_instructions(str: &str) -> Vec<char> {
    let barcode: Vec<_> = str.chars().collect();
    let possibles: Vec<_> = barcode
        .clone()
        .into_iter()
        .filter(|c| *c != '?')
        .unique()
        .collect();
    if possibles.len() == 0 {
        vec![barcode[0]]
    } else {
        find_instructions(&possibles, &barcode)
    }
}

pub fn count_all_instructions(barecodes: &str) -> usize {
    barecodes
        .lines()
        .map(|barecode| {
            let instruction = count_instructions(barecode);
            println!("{barecode:?}{instruction:?}");
            instruction.len()
        })
        .sum()
}

pub fn count_one_barecode(barecodes: &str) -> usize {
    let line = barecodes.lines().collect::<Vec<_>>().concat();
    let instructions: Vec<_> = barecodes
        .lines()
        .map(|barecode| {
            let instruction = count_instructions(barecode);
            instruction.iter().collect::<String>()
        })
        .collect();
    println!("{line:?}\n{instructions:?}");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_match() {
        assert!(matches(&['r', 'g', 'b'], &['r', 'g', 'b', 'r']));
    }

    #[test]
    fn it_count_instructions_of_one_barecode() {
        assert_eq!(count_all_instructions("?brorvr"), 6);
        assert_eq!(count_all_instructions("rgbrgbrgbr"), 3);
        assert_eq!(count_all_instructions("?rv"), 2);
        assert_eq!(count_all_instructions("?o??v???y"), 5);
    }

    #[test]
    fn it_works() {
        assert_eq!(count_all_instructions(inputs::EXAMPLE), 16);
        assert_eq!(count_all_instructions(inputs::INPUT), 7964);
    }

    #[test]
    fn it_works_part_2() {
        assert_eq!(count_one_barecode(inputs::EXAMPLE2), 16);
        assert_eq!(count_one_barecode(inputs::INPUT), 7964);
    }
}
