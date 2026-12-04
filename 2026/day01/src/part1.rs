use std::collections::HashMap;

pub fn solve(_input: &str) -> String {
    let arr = _input
        .trim()
        .split('\n')
        .map(|c| c.parse::<i32>().unwrap())
        .collect::<Vec<i32>>();

    let mut map: HashMap<i32, usize> = HashMap::new();

    for val in arr {
        *map.entry(val).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let top_three = &entries[..entries.len().min(3)];

    (top_three[0].0 * top_three[1].0 * top_three[2].0).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "186276");
    }
}
