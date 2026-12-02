mod inputs;

pub fn distance_simple(o: char, d: char) -> usize {
    let waypoints = "roygbv";
    let po = match waypoints.find(o) {
        Some(i) => i + 1,
        None => 0,
    };
    let reste = &waypoints[po..];
    match reste.find(d) {
        Some(i) => i + 1,
        None => reste.len() + distance_simple('0', d),
    }
}

pub fn distance(program: &str) -> usize {
    let mut dist = 0;
    let mut o = 'r';
    let mut prog: Vec<_> = program.chars().collect();
    let order = "rvbgyo";
    prog.sort_by(|a, b| {
        let pa = order.find(*a).unwrap();
        let pb = order.find(*b).unwrap();
        pa.cmp(&pb)
    });
    println!("{prog:?}");
    for c in prog {
        dist += distance_simple(o, c);
        o = c
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(distance("o"), 1);
        assert_eq!(distance("vrvbvg"), 33);
        assert_eq!(distance(inputs::INPUT), 5713);
    }
}
