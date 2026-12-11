use std::collections::HashMap;

use pathfinding::directed::dijkstra::dijkstra;

fn find_paths_region(_input: &str) -> i64 {
    let mut grid: HashMap<(i64, i64), char> = HashMap::new();

    for (r, line) in _input.lines().enumerate() {
        for (c, chr) in line.chars().enumerate() {
            grid.insert((r as i64, c as i64), chr);
        }
    }

    let robots = grid
        .iter()
        .filter_map(|(pos, item)| matches!(item, '@').then_some(pos))
        .copied()
        .collect::<Vec<(i64, i64)>>();

    let shelters = grid
        .iter()
        .filter_map(|(pos, item)| matches!(item, 'S').then_some(pos))
        .copied()
        .collect::<Vec<(i64, i64)>>();

    let result = dijkstra(
        &robots,
        |current| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .map(|offset| {
                    // for each robot in current, find next pos
                    let next_set = current
                        .iter()
                        .map(|r| {
                            let next = (r.0 + offset.0, r.1 + offset.1);
                            match grid.get(&next).unwrap() {
                                '.' => next,
                                '#' => *r,
                                '@' => next,
                                'S' => next,
                                _ => (-1, -1),
                            }
                        })
                        .collect::<Vec<(i64, i64)>>();
                    (next_set, 1)
                })
                .collect::<Vec<(Vec<(i64, i64)>, usize)>>()
        },
        |possible_ends| possible_ends.iter().all(|end| shelters.contains(end)),
    );

    result.unwrap().1 as i64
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
        assert_eq!(solve(EXAMPLE), "11424");
    }
}
