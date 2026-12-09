use crate::part1::{move_down, parse_input};

pub fn solve(_input: &str) -> String {
    let (seed, start, length) = parse_input(_input);

    let char_list = seed.clone().into_iter().collect::<Vec<char>>();

    ((start - 1 + 100000000000000)..(100000000000000 + start - 1 + length))
        .map(|i| char_list[move_down(i, seed.len() as i64) as usize])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "edebcaac");
    }
}
