mod inputs;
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

pub fn find_numbers(pressed: Vec<&str>, buttons: &[&str], found: &mut HashSet<usize>) {
    let n = pressed.len();
    if n == 2 {
        println!("{n}: {pressed:?}\n{found:?}\n");
    }
    for button in buttons {
        let mut new_pressed = pressed.clone();
        new_pressed.push(button);
        let display = calcul(&new_pressed);
        if found.contains(&display) {
            return;
        } else {
            found.insert(display);
            find_numbers(new_pressed, buttons, found);
        }
    }
}

pub fn sum_numbers_p2(inputs: &str) -> usize {
    let buttons: Vec<&str> = inputs.split_whitespace().collect();
    let mut found = HashSet::new();
    find_numbers(vec![], &buttons, &mut found);
    found.iter().sum()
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
