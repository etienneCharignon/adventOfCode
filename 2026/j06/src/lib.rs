mod inputs;
use std::{collections::HashMap, fmt::format, thread::current, vec};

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

pub fn find_corner(
    light: &(&usize, &Vec<usize>),
    net: &HashMap<usize, (i32, i32)>,
    manual: &HashMap<usize, Vec<usize>>,
) -> Option<usize> {
    light
        .1
        .iter()
        .copied()
        .filter(|n| n != light.0 && !net.contains_key(n))
        .find(|n| manual.get(n).unwrap().len() == 2)
}

pub fn find_next_border(
    light: &(&usize, &Vec<usize>),
    net: &HashMap<usize, (i32, i32)>,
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
    net: &HashMap<usize, (i32, i32)>,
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

pub fn affiche_net(sufix: &str, net: &HashMap<usize, (i32, i32)>) {
    println!("Réseau découvert {sufix} :");
    let mut lights: Vec<(&usize, &(i32, i32))> = net.iter().collect();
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
    let mut net = HashMap::<usize, (i32, i32)>::new();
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

pub fn untangle(
    manual: &HashMap<usize, Vec<usize>>,
    first_corner: (&usize, &Vec<usize>),
    first_border: usize,
) -> HashMap<usize, (i32, i32)> {
    let mut net = HashMap::<usize, (i32, i32)>::new();
    net.insert(*first_corner.0, (0, 0));
    let mut current = Some(first_border);
    let mut c = 1;
    while current.is_some() {
        let b = current.unwrap();
        net.insert(b, (0, c));
        c += 1;
        current = find_next_border(&(&b, manual.get(&b).unwrap()), &net, &manual);
        if current.is_none() {
            let corner = find_corner(&(&b, manual.get(&b).unwrap()), &net, &manual);
            net.insert(corner.unwrap(), (0, c));
        }
    }
    affiche_net("1", &net);
    let size = c;
    let mut r = 0;
    let mut first_previous_row = first_corner;
    let mut b;
    while r < size - 1 {
        println!("first_previous_row: {first_previous_row:?}");
        current = find_in_new_row(&first_previous_row, &net, &manual, true);
        b = current.unwrap();
        first_previous_row = (&b, manual.get(&b).unwrap());
        r += 1;
        let mut c = 0;
        while c <= size {
            let new = current.unwrap();
            net.insert(new, (r, c));
            c += 1;
            current = find_in_new_row(&(&new, manual.get(&new).unwrap()), &net, &manual, false);
            if current.is_none() {
                affiche_net("none", &net);
                println!("{new:?}");
            }
        }
    }
    affiche_net("avant dernière", &net);
    current = find_corner(&first_previous_row, &net, &manual);
    r += 1;
    let mut c = 0;
    while c < size {
        let new = current.unwrap();
        net.insert(new, (r, c));
        c += 1;
        current = find_next_border(&(&new, manual.get(&new).unwrap()), &net, &manual);
        if current.is_none() {
            match find_corner(&(&new, manual.get(&new).unwrap()), &net, &manual) {
                Some(corner) => {
                    net.insert(corner, (r, c));
                }
                None => {
                    affiche_net("none", &net);
                    println!("{new:?}");
                }
            }
            break;
        }
    }
    affiche_net("fin", &net);
    net
}

pub fn distance(a: &(i32, i32), b: &(i32, i32)) -> (i32, i32) {
    (b.0 - a.0, b.1 - a.1)
}

pub fn is_oriented(net: &HashMap<usize, (i32, i32)>) -> bool {
    let un = (47, 30);
    let deux = (29, 59);
    let trois = (56, 35);
    let n_un = net.get(&1).unwrap();
    let n_deux = net.get(&2).unwrap();
    let n_trois = net.get(&3).unwrap();
    distance(n_un, n_deux) == distance(&un, &deux)
        && distance(n_un, n_trois) == distance(&un, &trois)
        && distance(n_deux, n_trois) == distance(&deux, &trois)
}

pub fn find_orientation(inputs: &str, light_to_find: usize) -> String {
    let manual: HashMap<usize, Vec<usize>> = read(inputs);
    let corners: Vec<_> = manual.iter().filter(|(_, n)| n.len() == 2).collect();
    for corner in corners {
        for d in 0..=1 {
            let mut net = untangle(&manual, corner, corner.1[d]);
            if is_oriented(&net) {
                let pos = net.get(&light_to_find).unwrap();
                let offset = distance(net.get(&1).unwrap(), &(47, 30));
                return format!("{0:?}", (pos.0 + offset.0, pos.1 + offset.1));
            }
        }
    }
    String::from("not found")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works_p1() {
        assert_eq!(find_light_middle(inputs::EXAMPLE), 6);
        assert_eq!(find_light_middle(inputs::INPUTS), 551);
    }

    #[test]
    fn it_works_p2() {
        // assert_eq!(find_orientation(inputs::EXAMPLE, 7), "(12, 22)");
        assert_eq!(find_orientation(inputs::INPUTS, 2026), "(41, 53)");
    }
}
