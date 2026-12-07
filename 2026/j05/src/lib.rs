mod inputs;
use std::collections::HashMap;
use std::mem;
use std::{collections::HashSet, fmt::Display};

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

pub fn find_numbers(
    display: usize,
    pressed: Vec<&str>,
    buttons: &[&str],
    found: HashSet<usize>,
    memo: &mut HashMap<usize, HashSet<usize>>,
) -> HashSet<usize> {
    if memo.contains_key(&display) {
        return memo.get(&display).unwrap().clone();
    }
    let n = pressed.len();
    if n < 3 {
        println!("{n}: {pressed:?}\n{found:?}\n");
    }
    let mut all_found = HashSet::new();
    for button in buttons {
        let mut new_pressed = pressed.clone();
        new_pressed.push(button);
        // let display = calcul(&new_pressed);
        let new_display = push(button, &display);

        let branch_found = if found.contains(&new_display) || n == 2000 {
            found.clone()
        } else {
            let mut new_found = found.clone();
            new_found.insert(new_display);
            find_numbers(new_display, new_pressed, buttons, new_found, memo)
        };
        memo.insert(display, branch_found.clone());
        all_found.extend(branch_found);
    }
    all_found
}

pub fn sum_numbers_p2(inputs: &str) -> usize {
    let buttons: Vec<&str> = inputs.split_whitespace().collect();
    let mut memo = HashMap::<usize, HashSet<usize>>::new();
    find_numbers(0, vec![], &buttons, HashSet::new(), &mut memo)
        .iter()
        .sum()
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
        assert_eq!(sum_numbers_p2(inputs::INPUTS), 24710);
    }
}
