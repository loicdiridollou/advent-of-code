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
    let v: Vec<(i32, i32)> = connections.iter().copied().collect(); // or set.into_iter().collect()
    let slice: &[(i32, i32)] = &v;
    let grid = build_grid(slice);

    let center = grid.len().div_euclid(2);
    grid[center][center].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "6");
    }
}
