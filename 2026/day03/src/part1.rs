use std::collections::HashSet;

pub fn solve(_input: &str) -> String {
    let mut points: HashSet<(usize, usize)> = HashSet::new();

    for (r, row) in _input.lines().enumerate() {
        for (c, chr) in row.chars().enumerate() {
            if chr == '#' {
                points.insert((r, c));
            }
        }
    }

    let mut points_list = points.iter().collect::<Vec<&(usize, usize)>>();
    points_list.sort();

    let mut count = 0;

    for (i, p1) in points_list.iter().enumerate() {
        for p2 in points_list.iter().skip(i + 1) {
            // check same line
            if p1.0 == p2.0 && p1.1 < p2.1 {
                let width = p2.1 - p1.1;

                let p3 = (p1.0 + width, p1.1);
                let p4 = (p2.0 + width, p2.1);

                if points.contains(&p3) && points.contains(&p4) {
                    count += 1;
                }
            }
        }
    }

    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#...#
.....
..#.#
.....
#.#.#
";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "2");
    }
}
