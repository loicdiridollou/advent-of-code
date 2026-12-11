use std::collections::HashMap;

pub fn solve(_input: &str) -> String {
    let mut map: HashMap<(i32, i32), char> = HashMap::new();
    let mut queue: Vec<(i32, i32)> = vec![];

    for (r, line) in _input.lines().enumerate() {
        for (c, chr) in line.chars().enumerate() {
            map.insert((r as i32, c as i32), chr);
            if chr == '.' {
                queue.push((r as i32, c as i32));
            }
        }
    }

    let mut old_queue: Vec<(i32, i32)> = vec![];

    while queue != old_queue {
        let tmp_queue: Vec<(i32, i32)> = vec![];

        while let Some(curr) = queue.pop() {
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

            println!(
                "{}, {} - Left {} Right {} Up {} Down {}",
                curr.0, curr.1, x_neg_valid, x_valid, y_neg_valid, y_valid
            );
        }
    }

    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "");
    }
}
