use std::collections::HashSet;

pub fn solve(_input: &str) -> String {
    let mut points: HashSet<(i32, i32)> = HashSet::new();

    for (r, row) in _input.lines().enumerate() {
        for (c, chr) in row.chars().enumerate() {
            if chr == '#' {
                points.insert((r as i32, c as i32));
            }
        }
    }

    let mut points_list = points.iter().collect::<Vec<&(i32, i32)>>();
    points_list.sort_by_key(|c| (c.0, c.1));

    let mut count = 0;

    for (i, p1) in points_list.iter().enumerate() {
        for p2 in points_list.iter().skip(i + 1) {
            // check same line
            if p1.0 <= p2.0 && p1.1 < p2.1 {
                let p3: (i32, i32);
                let p4: (i32, i32);

                if p1.0 == p2.0 {
                    let width = p2.1 - p1.1;
                    p3 = (p1.0 + width, p1.1);
                    p4 = (p2.0 + width, p2.1);
                } else {
                    let h_shift = p2.1 - p1.1;
                    let v_shift = p2.0 - p1.0;
                    p3 = (p2.0 + h_shift, p2.1 - v_shift);
                    p4 = (p1.0 + h_shift, p1.1 - v_shift);
                }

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

    const EXAMPLE: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "5");
    }
}
