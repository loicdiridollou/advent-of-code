use std::collections::HashMap;

fn calculate_cost(map: &HashMap<(i32, i32), char>, rmax: usize, cmax: usize) -> i64 {
    let mut counter: i64 = 0;
    for r in 0..rmax {
        for c in 0..cmax {
            let val = match map.get(&(r as i32, c as i32)).unwrap() {
                '|' => 2 * (1 + r + 1000 * c),
                '-' => 3 * (1 + r + 1000 * c),
                'F' => 5 * (1 + r + 1000 * c),
                '7' => 7 * (1 + r + 1000 * c),
                'L' => 11 * (1 + r + 1000 * c),
                'J' => 13 * (1 + r + 1000 * c),
                _ => 0,
            };
            counter += val as i64;
        }
    }
    counter
}

#[allow(dead_code)]
fn plot_grid(map: &HashMap<(i32, i32), char>, rmax: usize, cmax: usize) {
    for r in 0..rmax {
        let mut tmp_vec: Vec<char> = vec![];
        for c in 0..cmax {
            tmp_vec.push(*map.get(&(r as i32, c as i32)).unwrap());
        }
        println!("{:?}", tmp_vec);
    }
}
pub fn solve(_input: &str) -> String {
    let mut map: HashMap<(i32, i32), char> = HashMap::new();
    let mut queue: Vec<(i32, i32)> = vec![];

    let rmax = _input.lines().count();
    let cmax = _input.lines().collect::<Vec<&str>>()[0].len();

    for (r, line) in _input.lines().enumerate() {
        for (c, chr) in line.chars().enumerate() {
            map.insert((r as i32, c as i32), chr);
            if chr == '.' {
                queue.push((r as i32, c as i32));
            }
        }
    }

    let mut queue_len = 0;

    while queue.len() != queue_len {
        queue_len = queue.len();
        let mut tmp_queue: Vec<(i32, i32)> = vec![];

        while let Some(curr) = queue.pop() {
            let mut x_neg_must_use = false;
            let mut x_must_use = false;
            let mut y_neg_must_use = false;
            let mut y_must_use = false;

            // left
            if map
                .get(&(curr.0, curr.1 - 1))
                .is_some_and(|c| ['-', 'F', 'L'].contains(c))
            {
                x_neg_must_use = true;
            }

            // right
            if map
                .get(&(curr.0, curr.1 + 1))
                .is_some_and(|c| ['-', '7', 'J'].contains(c))
            {
                x_must_use = true;
            }

            // down
            if map
                .get(&(curr.0 + 1, curr.1))
                .is_some_and(|c| ['|', 'L', 'J'].contains(c))
            {
                y_must_use = true;
            }

            // up
            if map
                .get(&(curr.0 - 1, curr.1))
                .is_some_and(|c| ['|', 'F', '7'].contains(c))
            {
                y_neg_must_use = true;
            }

            let total = [x_neg_must_use, x_must_use, y_neg_must_use, y_must_use];

            if total.iter().filter(|&&c| c).count() == 2 {
                if x_neg_must_use && x_must_use {
                    let val = map.get_mut(&curr).unwrap();
                    *val = '-';
                }
                if y_neg_must_use && y_must_use {
                    let val = map.get_mut(&curr).unwrap();
                    *val = '|';
                }
                if y_neg_must_use && x_must_use {
                    let val = map.get_mut(&curr).unwrap();
                    *val = 'L';
                }
                if x_neg_must_use && y_must_use {
                    let val = map.get_mut(&curr).unwrap();
                    *val = '7';
                }
                if x_must_use && y_must_use {
                    let val = map.get_mut(&curr).unwrap();
                    *val = 'F';
                }
                if y_neg_must_use && x_neg_must_use {
                    let val = map.get_mut(&curr).unwrap();
                    *val = 'J';
                }
                continue;
            }

            let mut x_neg_valid = false;
            let mut x_valid = false;
            let mut y_neg_valid = false;
            let mut y_valid = false;

            // left
            if map
                .get(&(curr.0, curr.1 - 1))
                .is_some_and(|c| ['.', '-', 'F', 'L'].contains(c))
            {
                x_neg_valid = true;
            }

            // right
            if map
                .get(&(curr.0, curr.1 + 1))
                .is_some_and(|c| ['.', '-', '7', 'J'].contains(c))
            {
                x_valid = true;
            }

            // down
            if map
                .get(&(curr.0 + 1, curr.1))
                .is_some_and(|c| ['.', '|', 'L', 'J'].contains(c))
            {
                y_valid = true;
            }

            // up
            if map
                .get(&(curr.0 - 1, curr.1))
                .is_some_and(|c| ['.', '|', 'F', '7'].contains(c))
            {
                y_neg_valid = true;
            }

            let total = [x_neg_valid, x_valid, y_neg_valid, y_valid];

            if total.iter().filter(|&&c| c).count() == 2 {
                if x_neg_valid && x_valid {
                    let val = map.get_mut(&curr).unwrap();
                    *val = '-';
                }
                if y_neg_valid && y_valid {
                    let val = map.get_mut(&curr).unwrap();
                    *val = '|';
                }
                if y_neg_valid && x_valid {
                    let val = map.get_mut(&curr).unwrap();
                    *val = 'L';
                }
                if x_neg_valid && y_valid {
                    let val = map.get_mut(&curr).unwrap();
                    *val = '7';
                }
                if x_valid && y_valid {
                    let val = map.get_mut(&curr).unwrap();
                    *val = 'F';
                }
                if y_neg_valid && x_neg_valid {
                    let val = map.get_mut(&curr).unwrap();
                    *val = 'J';
                }
            } else {
                tmp_queue.push(curr);
            }
        }
        queue = tmp_queue;
    }

    calculate_cost(&map, rmax, cmax).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "290521");
    }
}
