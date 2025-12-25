mod inputs;
use std::cmp::Reverse;
use std::collections::HashSet;

use itertools::Itertools;

#[derive(Debug, PartialEq, Copy, Clone, Hash, Eq)]
pub struct Pos {
    x: i64,
    y: i64,
}

impl Pos {
    pub fn as_tuple(&self) -> (f64, f64) {
        (self.x as f64, self.y as f64)
    }
}

pub fn surface(p1: Pos, p2: Pos) -> i64 {
    let l = (p2.x - p1.x).abs() + 1;
    let h = (p2.y - p1.y).abs() + 1;
    l * h
}

pub fn trouve_retangle_max(entrée: &str) -> i64 {
    entrée
        .lines()
        .map(|l| {
            let pos: Vec<_> = l.split(',').map(|n| n.parse().unwrap()).collect();
            Pos {
                x: pos[0],
                y: pos[1],
            }
        })
        .combinations(2)
        .map(|pair| surface(pair[0], pair[1]))
        .max()
        .unwrap()
}

pub fn segments_intersect(segment1: &(Pos, Pos), segment2: &(Pos, Pos)) -> bool {
    let (horiz, vert) = if segment1.0.y == segment1.1.y {
        (segment1, segment2)
    } else {
        (segment2, segment1)
    };

    let y_horiz = horiz.0.y;
    let x_min_horiz = horiz.0.x.min(horiz.1.x);
    let x_max_horiz = horiz.0.x.max(horiz.1.x);

    let x_vert = vert.0.x;
    let y_min_vert = vert.0.y.min(vert.1.y);
    let y_max_vert = vert.0.y.max(vert.1.y);
    x_min_horiz < x_vert && x_vert < x_max_horiz && y_min_vert < y_horiz && y_horiz < y_max_vert
}

pub fn segment_contient(segment: &(Pos, Pos), tuile: &Pos) -> bool {
    if segment.0.y == segment.1.y {
        let min = segment.0.x.min(segment.1.x);
        let max = segment.0.x.max(segment.1.x);
        tuile.y == segment.0.y && min < tuile.x && tuile.x < max
    } else {
        let min = segment.0.y.min(segment.1.y);
        let max = segment.0.y.max(segment.1.y);
        tuile.x == segment.0.x && min < tuile.y && tuile.y < max
    }
}

pub fn contient(rect: &[Pos], tuile: &Pos) -> bool {
    let p1 = &rect[0];
    let p2 = &rect[1];

    let x_min = p1.x.min(p2.x);
    let x_max = p1.x.max(p2.x);
    let y_min = p1.y.min(p2.y);
    let y_max = p1.y.max(p2.y);

    tuile.x > x_min && tuile.x < x_max && tuile.y > y_min && tuile.y < y_max
}

pub fn contient_ligne(rect: &[Pos], segment: &(Pos, Pos)) -> bool {
    let p1 = &rect[0];
    let p2 = &rect[1];

    let x_min = p1.x.min(p2.x);
    let x_max = p1.x.max(p2.x);
    let y_min = p1.y.min(p2.y);
    let y_max = p1.y.max(p2.y);

    let (p1, p2) = if segment.0.y == segment.1.y {
        let x_min = segment.0.x.min(segment.1.x);
        let x_max = segment.0.x.max(segment.1.x);
        (
            Pos {
                x: x_min + 1,
                y: segment.0.y,
            },
            Pos {
                x: x_max - 1,
                y: segment.1.y,
            },
        )
    } else {
        let y_min = segment.0.y.min(segment.1.y);
        let y_max = segment.0.y.max(segment.1.y);
        (
            Pos {
                x: segment.0.x,
                y: y_min + 1,
            },
            Pos {
                x: segment.0.x,
                y: y_max - 1,
            },
        )
    };
    let debut_dans = x_min < p1.x && p1.x < x_max && y_min < p1.y && p1.y < y_max;
    let fin_dans = x_min < p2.x && p2.x < x_max && y_min < p2.y && p2.y < y_max;
    debut_dans && fin_dans
}

pub fn intersectionne(segment: (Pos, Pos), lignes: &HashSet<(Pos, Pos)>) -> bool {
    lignes.iter().any(|l| segments_intersect(&segment, l))
}

pub fn est_dans_lacet(
    rect: &[Pos],
    lignes_verticales: &HashSet<(Pos, Pos)>,
    lignes_horisontales: &HashSet<(Pos, Pos)>,
) -> bool {
    let p1 = rect[0];
    let p2 = rect[1];
    let intersection = intersectionne((p1, Pos { x: p2.x, y: p1.y }), lignes_verticales)
        || intersectionne((p2, Pos { x: p1.x, y: p2.y }), lignes_verticales)
        || intersectionne((p1, Pos { x: p1.x, y: p2.y }), lignes_horisontales)
        || intersectionne((p2, Pos { x: p2.x, y: p1.y }), lignes_horisontales)
        || lignes_verticales.iter().any(|l| contient_ligne(rect, l))
        || lignes_horisontales.iter().any(|l| contient_ligne(rect, l));
    !intersection
}

pub fn trouve_retangle_max_inclus(entrée: &str) -> (Vec<Pos>, i64) {
    let points: Vec<_> = entrée
        .lines()
        .map(|l| {
            let pos: Vec<_> = l.split(',').map(|n| n.parse().unwrap()).collect();
            Pos {
                x: pos[0],
                y: pos[1],
            }
        })
        .collect();
    let mut lignes_verticales: HashSet<(Pos, Pos)> = HashSet::new();
    let mut lignes_horisontales: HashSet<(Pos, Pos)> = HashSet::new();
    for i in 0..points.len() - 1 {
        let p1 = points[i];
        let p2 = points[i + 1];
        if p1.x == p2.x {
            lignes_verticales.insert((p1, p2));
        } else {
            lignes_horisontales.insert((p1, p2));
        }
    }
    let p1 = points[0];
    let p2 = points[points.len() - 1];
    if p1.x == p2.x {
        lignes_verticales.insert((p1, p2));
    } else {
        lignes_horisontales.insert((p1, p2));
    }

    let mut surfaces: Vec<_> = points
        .clone()
        .into_iter()
        .combinations(2)
        .filter(|pair| est_dans_lacet(pair, &lignes_verticales, &lignes_horisontales))
        .map(|pair| (pair.clone(), surface(pair[0], pair[1])))
        .collect();
    // *surfaces.iter().map(|(_, s)| s).max().unwrap()
    surfaces.sort_by_key(|s| Reverse(s.1));
    surfaces[0].clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn il_calcule_une_surface() {
        assert_eq!(surface(Pos { x: 2, y: 5 }, Pos { x: 9, y: 7 }), 24);
        assert_eq!(surface(Pos { x: 2, y: 5 }, Pos { x: 11, y: 1 }), 50);
    }

    #[test]
    fn il_trouve_la_surface_max() {
        assert_eq!(trouve_retangle_max(inputs::EXEMPLE), 50);
        assert_eq!(trouve_retangle_max(inputs::INPUT), 4765757080);
    }

    #[test]
    fn il_identifie_une_intersection() {
        assert!(segments_intersect(
            &(Pos { x: 1, y: 3 }, Pos { x: 1, y: 1 }),
            &(Pos { x: 0, y: 2 }, Pos { x: 2, y: 2 }),
        ));
        assert!(!segments_intersect(
            &(Pos { x: 0, y: 1 }, Pos { x: 0, y: 3 }),
            &(Pos { x: 0, y: 2 }, Pos { x: 2, y: 2 }),
        ));
        assert!(!segments_intersect(
            &(Pos { x: 1, y: 1 }, Pos { x: 1, y: 3 }),
            &(Pos { x: 0, y: 1 }, Pos { x: 2, y: 1 }),
        ));
        assert!(!segments_intersect(
            &(Pos { x: 1, y: 1 }, Pos { x: 1, y: 3 }),
            &(Pos { x: 0, y: 3 }, Pos { x: 2, y: 3 }),
        ));
    }

    #[test]
    fn il_trouve_la_surface_max_incluse() {
        assert_eq!(trouve_retangle_max_inclus(inputs::EXEMPLE).1, 24);
        assert_eq!(trouve_retangle_max_inclus(inputs::INPUT).1, 1498673376);
    }
}
