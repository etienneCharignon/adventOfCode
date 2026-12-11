mod inputs;
use std::{collections::HashMap, thread::current, vec};

pub fn insert_values(manual: &mut HashMap<usize, Vec<usize>>, key: usize, values: &Vec<usize>) {
    for v in values {
        manual.entry(key).or_default().push(*v);
    }
}

pub fn read(inputs: &str) -> HashMap<usize, Vec<usize>> {
    inputs
        .lines()
        .fold(HashMap::<usize, Vec<usize>>::new(), |mut manual, line| {
            let (light, neigbour_string) = line.split_once('-').unwrap();
            let neigbour = neigbour_string
                .split(',')
                .map(|s| s.parse::<usize>().unwrap())
                .collect();
            let l = light.parse::<usize>().unwrap();
            insert_values(&mut manual, l, &neigbour);
            for n in neigbour {
                insert_values(&mut manual, n, &vec![l]);
            }
            manual
        })
}

pub fn find_next_border(
    light: &(&usize, &Vec<usize>),
    net: &HashMap<usize, (usize, usize)>,
    manual: &HashMap<usize, Vec<usize>>,
) -> Option<usize> {
    light
        .1
        .iter()
        .copied()
        .filter(|n| n != light.0 && !net.contains_key(n))
        .find(|n| manual.get(n).unwrap().len() == 3)
}

pub fn find_in_new_row(
    light: &(&usize, &Vec<usize>),
    net: &HashMap<usize, (usize, usize)>,
    manual: &HashMap<usize, Vec<usize>>,
    border: bool,
) -> Option<usize> {
    // println!("{light:?}");
    light
        .1
        .iter()
        .copied()
        .filter(|n| !net.contains_key(n))
        .find(|n| {
            let neigbours = manual.get(n).unwrap();
            neigbours.len() == 3 && border
                || neigbours
                    .iter()
                    .any(|n2| n2 != light.0 && net.contains_key(n2))
        })
}

pub fn affiche_net(sufix: &str, net: &HashMap<usize, (usize, usize)>) {
    println!("Réseau découvert {sufix} :");
    let mut lights: Vec<(&usize, &(usize, usize))> = net.iter().collect();
    lights.sort_by(|a, b| a.1.cmp(b.1));
    let mut r = 0;
    for l in lights {
        if l.1.0 == r {
            if l.1.1 != 0 {
                print!("-");
            }
        } else {
            println!();
            r = l.1.0;
        }
        print!("{0:05}", l.0);
    }
    println!();
}

pub fn find_light_middle(inputs: &str) -> usize {
    let manual: HashMap<usize, Vec<usize>> = read(inputs);
    println!("{manual:?}");
    let corners: Vec<_> = manual.iter().filter(|(_, n)| n.len() == 2).collect();
    let mut net = HashMap::<usize, (usize, usize)>::new();
    let first_corner = corners[0];
    println!("first corner : {first_corner:?}");
    net.insert(*first_corner.0, (0, 0));
    let mut current = find_next_border(&first_corner, &net, &manual);
    let mut c = 1;
    while current.is_some() {
        let b = current.unwrap();
        net.insert(b, (0, c));
        c += 1;
        current = find_next_border(&(&b, manual.get(&b).unwrap()), &net, &manual);
    }
    affiche_net("1", &net);
    let size = c;
    let middle = size / 2;
    let mut r = 0;
    let mut first_previous_row = first_corner;
    let mut b;
    while r <= size {
        println!("first_previous_row: {first_previous_row:?}");
        current = find_in_new_row(&first_previous_row, &net, &manual, true);
        b = current.unwrap();
        first_previous_row = (&b, manual.get(&b).unwrap());
        r += 1;
        let mut c = 0;
        while c <= size {
            let new = current.unwrap();
            net.insert(new, (r, c));
            if r == middle && c == middle {
                affiche_net("fin", &net);
                return new;
            }
            c += 1;
            current = find_in_new_row(&(&new, manual.get(&new).unwrap()), &net, &manual, c == size);
            if current.is_none() {
                affiche_net("none", &net);
                println!("{new:?}");
            }
        }
        affiche_net("2", &net);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(find_light_middle(inputs::EXAMPLE), 6);
        assert_eq!(find_light_middle(inputs::INPUTS), 551);
    }
}
