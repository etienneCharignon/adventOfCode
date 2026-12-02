mod inputs;

pub fn distance(o: char, d: char) -> usize {
    let waypoints = "roygbv";
    let follow = match waypoints.split_once(o) {
        Some((_, b)) => b,
        None => waypoints,
    };
    match follow.find(d) {
        Some(i) => i + 1,
        None => follow.len() + distance('0', d),
    }
}

pub fn distances(program: &str) -> usize {
    let mut prog: Vec<_> = program.chars().collect();
    let order = "rvbgyo";
    prog.sort_by(|a, b| {
        let pa = order.find(*a).unwrap();
        let pb = order.find(*b).unwrap();
        pa.cmp(&pb)
    });
    println!("{prog:?}");
    prog.insert(0, 'r');
    prog.windows(2).map(|w| distance(w[0], w[1])).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(distances("o"), 1);
        assert_eq!(distances("vrvbvg"), 33);
        assert_eq!(distances(inputs::INPUT), 5713);
    }
}
