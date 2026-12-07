mod inputs;
use std::collections::HashSet;

use itertools::Itertools;

pub fn push(button: &str, display: &usize) -> usize {
    let new_display = match &button[1..button.len() - 1] {
        o if o.starts_with("*") => &o[1..].parse::<usize>().unwrap() * display,
        o if o.starts_with("/") => display / &o[1..].parse::<usize>().unwrap(),
        o if o.chars().all(|c| c.is_ascii_digit()) => display * 10 + o.parse::<usize>().unwrap(),
        o if o.contains("->") => {
            let digits: Vec<_> = o.split("->").collect();
            display
                .to_string()
                .replace(digits[0], digits[1])
                .parse::<usize>()
                .unwrap()
        }
        "oct" => format!("{display:o}").parse::<usize>().unwrap(),
        "bksp" => {
            let mut str = display.to_string();
            str.pop();
            if str.is_empty() {
                0
            } else {
                str.parse::<usize>().unwrap()
            }
        }
        _ => panic!("bouton inconnu {button:?}"),
    };
    if new_display > 9999 {
        *display
    } else {
        new_display
    }
}

pub fn calcul(buttons: &Vec<&str>) -> usize {
    let mut display = 0;
    for b in buttons {
        display = push(b, &display);
    }
    display
}

pub fn sum_numbers_p1(inputs: &str) -> usize {
    let buttons: Vec<&str> = inputs.split_whitespace().collect();
    std::iter::repeat_n(buttons, 3)
        .multi_cartesian_product()
        .map(|tree_buttons| {
            let display = calcul(&tree_buttons);
            println!("{display:?} : {tree_buttons:?}");
            display
        })
        .unique()
        .sum()
}

pub fn find_numbers(buttons: Vec<&str>) -> HashSet<usize> {
    let mut reachabled: HashSet<usize> = HashSet::new();
    let mut discovered = HashSet::new();
    discovered.insert(0);
    while let Some(&display) = discovered.iter().next() {
        discovered.remove(&display);
        reachabled.insert(display);
        for button in &buttons {
            let new_display = push(button, &display);
            if !reachabled.contains(&new_display) {
                discovered.insert(new_display);
            }
        }
    }
    reachabled
}

pub fn sum_numbers_p2(inputs: &str) -> usize {
    let buttons: Vec<&str> = inputs.split_whitespace().collect();
    find_numbers(buttons).iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works_p1() {
        assert_eq!(sum_numbers_p1(inputs::EXAMPLE), 4268);
        assert_eq!(sum_numbers_p1(inputs::INPUTS), 24710);
    }

    #[test]
    fn it_works_p2() {
        assert_eq!(sum_numbers_p2(inputs::EXAMPLE), 35332647);
        assert_eq!(sum_numbers_p2(inputs::INPUTS), 41211994);
    }
}
