use std::collections::{HashSet, VecDeque};

fn find_paths_region(_input: &str) -> i64 {
    let mut available: HashSet<(usize, usize)> = HashSet::new();
    let mut robots: HashSet<(usize, usize)> = HashSet::new();
    let mut targets: HashSet<(usize, usize)> = HashSet::new();

    let height = _input.lines().collect::<Vec<&str>>().len();
    let width = _input.lines().collect::<Vec<&str>>()[0].len();

    for (r, line) in _input.lines().enumerate() {
        for (c, chr) in line.chars().enumerate() {
            if chr == '.' {
                available.insert((r, c));
            } else if chr == '@' {
                robots.insert((r, c));
            } else if chr == 'S' {
                available.insert((r, c));
                targets.insert((r, c));
            }
        }
    }

    let mut count = 0;

    for robot in robots.iter() {
        let mut visited: HashSet<(usize, usize)> = HashSet::new();
        let mut queue: VecDeque<((usize, usize), usize)> = VecDeque::new();

        queue.push_front((*robot, 0));

        while let Some((curr, step)) = queue.pop_front() {
            if targets.contains(&curr) {
                count += step;
                break;
            }
            visited.insert((curr.0, curr.1));
            // up
            if curr.0 > 0
                && available.contains(&(curr.0 - 1, curr.1))
                && !visited.contains(&(curr.0 - 1, curr.1))
            {
                queue.push_back(((curr.0 - 1, curr.1), step + 1));
            }
            // down
            if curr.0 < height - 1
                && available.contains(&(curr.0 + 1, curr.1))
                && !visited.contains(&(curr.0 + 1, curr.1))
            {
                queue.push_back(((curr.0 + 1, curr.1), step + 1));
            }
            // left
            if curr.1 > 0
                && available.contains(&(curr.0, curr.1 - 1))
                && !visited.contains(&(curr.0, curr.1 - 1))
            {
                queue.push_back(((curr.0, curr.1 - 1), step + 1));
            }
            // right
            if curr.1 < width - 1
                && available.contains(&(curr.0, curr.1 + 1))
                && !visited.contains(&(curr.0, curr.1 + 1))
            {
                queue.push_back(((curr.0, curr.1 + 1), step + 1));
            }
        }
    }

    count as i64
}

pub fn solve(_input: &str) -> String {
    _input
        .split("\n\n")
        .map(find_paths_region)
        .product::<i64>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "48384");
    }
}
