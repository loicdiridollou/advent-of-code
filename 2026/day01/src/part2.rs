use std::collections::HashMap;

pub fn solve(_input: &str) -> String {
    let arr = _input.trim().split('\n').collect::<Vec<&str>>();

    let mut map: HashMap<&str, usize> = HashMap::default();

    for val in arr {
        map.entry(val)
            .and_modify(|c| {
                *c += 1;
            })
            .or_insert(1);
    }

    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by_key(|a| a.1);

    let top_three = &entries[..entries.len().min(3)];

    (top_three[0].0.parse::<i32>().unwrap()
        * top_three[1].0.parse::<i32>().unwrap()
        * top_three[2].0.parse::<i32>().unwrap())
    .to_string()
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
        assert_eq!(solve(EXAMPLE), "193050");
    }
}
