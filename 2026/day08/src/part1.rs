pub fn parse_input(_input: &str) -> (Vec<char>, i64, i64) {
    let lines = _input.lines().collect::<Vec<&str>>();
    let seed = lines[0].split(": ").collect::<Vec<&str>>()[1]
        .chars()
        .collect::<Vec<char>>();
    let start = lines[1].split(": ").collect::<Vec<&str>>()[1]
        .parse::<i64>()
        .unwrap();
    let length = lines[2].split(": ").collect::<Vec<&str>>()[1]
        .parse::<i64>()
        .unwrap();
    (seed, start, length)
}

pub fn move_down(mut position: i64, seed_len: i64) -> i64 {
    if position < seed_len {
        return position;
    } else if position - seed_len == 0 {
        return 0;
    }

    position -= seed_len - 1;

    let mut step = position.isqrt() / 2;

    while step * (step + 1) / 2 < position {
        step += 1;
    }

    move_down(step - 1 + (step * (step + 1)) / 2 - position, seed_len)
}

pub fn solve(_input: &str) -> String {
    let (seed, start, length) = parse_input(_input);

    let char_list = seed.clone().into_iter().collect::<Vec<char>>();

    ((start - 1)..(start - 1 + length))
        .map(|c| char_list[move_down(c, seed.len() as i64) as usize])
        .collect::<Vec<char>>()
        .iter()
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
        assert_eq!(solve(EXAMPLE), "dceacbed");
    }
}
