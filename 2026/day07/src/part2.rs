use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

use regex::Regex;

/// Point whose position part 2 asks for.
const TARGET: &str = "X";

/// Exact rational number, always stored in lowest terms with `den > 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ratio {
    num: i128,
    den: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

impl Ratio {
    const ZERO: Ratio = Ratio { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Ratio {
        assert!(den != 0, "zero denominator");
        let g = gcd(num, den).max(1);
        let s = if den < 0 { -1 } else { 1 };
        Ratio {
            num: s * num / g,
            den: s * den / g,
        }
    }

    fn int(n: i128) -> Ratio {
        Ratio::new(n, 1)
    }

    fn is_zero(&self) -> bool {
        self.num == 0
    }

    fn neg(self) -> Ratio {
        Ratio::new(-self.num, self.den)
    }

    fn sub(self, o: Ratio) -> Ratio {
        Ratio::new(self.num * o.den - o.num * self.den, self.den * o.den)
    }

    fn mul(self, o: Ratio) -> Ratio {
        Ratio::new(self.num * o.num, self.den * o.den)
    }

    fn div(self, o: Ratio) -> Ratio {
        Ratio::new(self.num * o.den, self.den * o.num)
    }
}

impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

/// One linear equation along a single axis: sum(coef * var) = constant.
type Equation<'a> = (HashMap<&'a str, Ratio>, Ratio);

/// Adds the terms of an equation, merging repeated names (e.g. `X between Y and Y`).
fn equation<'a>(terms: &[(&'a str, Ratio)], constant: Ratio) -> Equation<'a> {
    let mut coefs: HashMap<&str, Ratio> = HashMap::new();
    for &(name, k) in terms {
        let e = coefs.entry(name).or_insert(Ratio::ZERO);
        *e = e.sub(k.neg());
    }
    (coefs, constant)
}

/// Turns every clue into one equation for rows and one for columns.
fn parse(input: &str) -> (Vec<Equation<'_>>, Vec<Equation<'_>>) {
    let at = Regex::new(r"^(\w+) is at (-?\d+),(-?\d+)$").unwrap();
    let rel = Regex::new(r"^(\w+) is ([+-]?\d+),([+-]?\d+) from (\w+)$").unwrap();
    let mid = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

    let one = Ratio::int(1);
    let half = Ratio::new(-1, 2);
    let (mut rows, mut cols) = (Vec::new(), Vec::new());

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(m) = at.captures(line) {
            let (x, r, c) = (m.get(1).unwrap().as_str(), &m[2], &m[3]);
            rows.push(equation(&[(x, one)], Ratio::int(r.parse().unwrap())));
            cols.push(equation(&[(x, one)], Ratio::int(c.parse().unwrap())));
        } else if let Some(m) = rel.captures(line) {
            // x is +dr,+dc from y  ->  x - y = d
            let (x, y) = (m.get(1).unwrap().as_str(), m.get(4).unwrap().as_str());
            let terms = [(x, one), (y, one.neg())];
            rows.push(equation(&terms, Ratio::int(m[2].parse().unwrap())));
            cols.push(equation(&terms, Ratio::int(m[3].parse().unwrap())));
        } else if let Some(m) = mid.captures(line) {
            // x is between y and z  ->  x - y/2 - z/2 = 0
            let name = |i| m.get(i).unwrap().as_str();
            let terms = [(name(1), one), (name(2), half), (name(3), half)];
            rows.push(equation(&terms, Ratio::ZERO));
            cols.push(equation(&terms, Ratio::ZERO));
        } else {
            panic!("can't parse: {line:?}");
        }
    }
    (rows, cols)
}

/// Gauss-Jordan elimination over exact rationals.
///
/// Returns the variables that are fully determined, plus the number of
/// contradicting equations (`0 = nonzero`).
fn solve_axis<K: Copy + Ord + Hash>(
    eqs: Vec<(HashMap<K, Ratio>, Ratio)>,
) -> (HashMap<K, Ratio>, usize) {
    // pivot variable -> (row coefficients, constant); the pivot coefficient is
    // always 1 and a pivot never appears in another pivot's row.
    let mut piv: HashMap<K, (HashMap<K, Ratio>, Ratio)> = HashMap::new();
    let mut inconsistent = 0;

    for (mut coefs, mut b) in eqs {
        coefs.retain(|_, v| !v.is_zero());

        // Reduce the new equation by the pivots found so far.
        for (p, (pc, pb)) in &piv {
            if let Some(&f) = coefs.get(p) {
                for (k, v) in pc {
                    let e = coefs.entry(*k).or_insert(Ratio::ZERO);
                    *e = e.sub(f.mul(*v));
                }
                b = b.sub(f.mul(*pb));
                coefs.retain(|_, v| !v.is_zero());
            }
        }

        // Nothing left: either redundant (0 = 0) or a contradiction.
        let Some(&p) = coefs.keys().min() else {
            if !b.is_zero() {
                inconsistent += 1;
            }
            continue;
        };

        // Normalise so the pivot coefficient is 1.
        let f = coefs[&p];
        for v in coefs.values_mut() {
            *v = v.div(f);
        }
        b = b.div(f);

        // Eliminate the new pivot from every existing pivot row.
        for (qc, qb) in piv.values_mut() {
            if let Some(g) = qc.get(&p).copied() {
                for (k, v) in &coefs {
                    let e = qc.entry(*k).or_insert(Ratio::ZERO);
                    *e = e.sub(g.mul(*v));
                }
                *qb = qb.sub(g.mul(b));
                qc.retain(|_, v| !v.is_zero());
            }
        }
        piv.insert(p, (coefs, b));
    }

    // A variable is determined when its pivot row has no free variables left.
    let solved = piv
        .into_iter()
        .filter(|(_, (c, _))| c.len() == 1)
        .map(|(p, (_, b))| (p, b))
        .collect();
    (solved, inconsistent)
}

fn locate(input: &str, target: &str) -> String {
    let (rows, cols) = parse(input);
    let (r, bad_r) = solve_axis(rows);
    let (c, bad_c) = solve_axis(cols);
    assert_eq!(bad_r + bad_c, 0, "the clues contradict each other");

    match (r.get(target), c.get(target)) {
        (Some(r), Some(c)) => format!("{r},{c}"),
        _ => format!("{target} can't be determined"),
    }
}

pub fn solve(input: &str) -> String {
    locate(input, TARGET)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn example() {
        assert_eq!(locate(EXAMPLE, "SHOVEL"), "10185,13797");
    }

    #[test]
    fn unconstrained_point_is_not_determined() {
        assert_eq!(locate(EXAMPLE, "G"), "G can't be determined");
    }
}
