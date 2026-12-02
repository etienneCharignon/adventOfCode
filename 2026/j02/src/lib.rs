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
    for c in program.chars() {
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
        assert_eq!(distance("oygbv"), 5);
        assert_eq!(distance("roygbv"), 11);
        assert_eq!(distance("vbgyor"), 30);
        assert_eq!(distance(inputs::INPUT), 3564);
    }
}
