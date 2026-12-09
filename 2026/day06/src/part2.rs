use std::collections::{HashMap, HashSet};

fn build_grid(edges: &[(i32, i32)]) -> Vec<Vec<i32>> {
    let mut adj: HashMap<i32, Vec<i32>> = HashMap::new();
    for &(a, b) in edges {
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }

    let corner = *adj.iter().find(|(_, v)| v.len() == 2).unwrap().0;

    let mut row = vec![corner];
    let mut prev = None;
    let mut cur = corner;
    loop {
        let next = adj[&cur]
            .iter()
            .copied()
            .find(|n| Some(*n) != prev && adj[n].len() < 4 && !row.contains(n));
        match next {
            Some(n) => {
                row.push(n);
                prev = Some(cur);
                cur = n;
            }
            None => break,
        }
        if adj[&cur].len() == 2 {
            break;
        }
    }

    let mut seen: HashSet<i32> = row.iter().copied().collect();
    let mut grid = vec![row];
    loop {
        let next: Vec<i32> = grid
            .last()
            .unwrap()
            .iter()
            .filter_map(|n| adj[n].iter().copied().find(|m| !seen.contains(m)))
            .collect();
        if next.is_empty() {
            break;
        }
        seen.extend(&next);
        grid.push(next);
    }
    grid
}

pub fn rotate_clockwise(matrix: &mut [Vec<i32>]) {
    let n = matrix.len();

    // 1. Transpose across the main diagonal
    for i in 0..n {
        for j in (i + 1)..n {
            let (left, right) = matrix.split_at_mut(j);
            std::mem::swap(&mut left[i][j], &mut right[0][i]);
        }
    }

    // 2. Reverse each row
    for row in matrix.iter_mut() {
        row.reverse();
    }
}

pub fn solve(_input: &str) -> String {
    let mut connections: HashSet<(i32, i32)> = HashSet::new();
    let mut map_set: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut all_points: HashSet<i32> = HashSet::new();

    for line in _input.lines() {
        let left = line.split('-').collect::<Vec<&str>>()[0].parse().unwrap();
        let right = line.split('-').collect::<Vec<&str>>()[1]
            .split(',')
            .collect::<Vec<&str>>();
        all_points.insert(left);

        for el in right {
            all_points.insert(el.parse().unwrap());
            connections.insert((left, el.parse().unwrap()));
            map_set
                .entry(left)
                .or_insert(vec![])
                .push(el.parse().unwrap());
            map_set
                .entry(el.parse().unwrap())
                .or_insert(vec![])
                .push(left);
        }
    }
    let v: Vec<(i32, i32)> = connections.iter().copied().collect();
    let slice: &[(i32, i32)] = &v;
    let mut grid = build_grid(slice);

    loop {
        let mut id_1: (usize, usize) = (0, 0);
        let mut id_2: (usize, usize) = (0, 0);
        let mut id_3: (usize, usize) = (0, 0);
        let mut id_7: (usize, usize) = (0, 0);
        for (r, row) in grid.iter().enumerate() {
            for (c, chr) in row.iter().enumerate() {
                if *chr == 1 {
                    id_1 = (r, c)
                } else if *chr == 2 {
                    id_2 = (r, c)
                } else if *chr == 3 {
                    id_3 = (r, c)
                } else if *chr == 2026 {
                    id_7 = (r, c)
                }
            }
        }

        let val_1_2_0 = id_2.0 as i32 - id_1.0 as i32;
        let val_1_2_1 = id_2.1 as i32 - id_1.1 as i32;
        let val_2_3_0 = id_3.0 as i32 - id_2.0 as i32;
        let val_2_3_1 = id_3.1 as i32 - id_2.1 as i32;

        if val_1_2_0 == 29 - 47
            && val_1_2_1 == 59 - 30
            && val_2_3_0 == 56 - 29
            && val_2_3_1 == 35 - 59
        {
            return format!(
                "{},{}",
                -(id_1.0 as i32) + 47 + id_7.0 as i32,
                -(id_1.1 as i32) + 30 + id_7.1 as i32,
            );
        } else {
            rotate_clockwise(&mut grid);
        }
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     const EXAMPLE: &str = "";
//
//     #[test]
//     fn example() {
//         assert_eq!(solve(EXAMPLE), "");
//     }
// }
