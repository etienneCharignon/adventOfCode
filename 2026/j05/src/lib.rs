mod inputs;
use itertools::Itertools;

pub fn push(button: &str, display: &usize) -> usize {
    match &button[1..button.len() - 1] {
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
    }
}

pub fn calcul(buttons: &Vec<&str>) -> usize {
    let mut display = 0;
    for b in buttons {
        display = push(b, &display);
    }
    display
}

pub fn sum_numbers(inputs: &str) -> usize {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(sum_numbers(inputs::EXAMPLE), 4268);
        assert_eq!(sum_numbers(inputs::INPUTS), 24710);
    }
}
