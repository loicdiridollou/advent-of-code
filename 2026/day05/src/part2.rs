use std::collections::HashSet;

use regex::Regex;

fn apply_instruction(instr: &str, mut screen: i32) -> i32 {
    let reg_press = Regex::new(r"^\[(.{1})\]$").unwrap();
    let multiply = Regex::new(r"^\[\*(.*)\]$").unwrap();
    let divide = Regex::new(r"^\[\/(.*)\]$").unwrap();
    let replace = Regex::new(r"^\[(.*)->(.*)]$").unwrap();
    let oct = Regex::new(r"^\[oct]$").unwrap();
    let bksp = Regex::new(r"^\[bksp]$").unwrap();

    let old_screen = screen;

    match instr {
        s if reg_press.is_match(s) => {
            screen = screen * 10
                + (reg_press
                    .captures(instr)
                    .unwrap()
                    .get(1)
                    .map(|c| c.as_str())
                    .unwrap()
                    .parse::<i32>()
                    .unwrap())
        }

        s if multiply.is_match(s) => {
            screen *= multiply
                .captures(instr)
                .unwrap()
                .get(1)
                .map(|c| c.as_str())
                .unwrap()
                .parse::<i32>()
                .unwrap()
        }

        s if divide.is_match(s) => {
            screen /= divide
                .captures(instr)
                .unwrap()
                .get(1)
                .map(|c| c.as_str())
                .unwrap()
                .parse::<i32>()
                .unwrap()
        }

        s if replace.is_match(s) => {
            let to_remove = replace
                .captures(instr)
                .unwrap()
                .get(1)
                .map(|c| c.as_str())
                .unwrap();
            let to_replace = replace
                .captures(instr)
                .unwrap()
                .get(2)
                .map(|c| c.as_str())
                .unwrap();

            screen = screen
                .to_string()
                .replace(to_remove, to_replace)
                .parse::<i32>()
                .unwrap();
        }
        s if oct.is_match(s) => screen = format!("{:o}", screen).parse::<i32>().unwrap(),
        s if bksp.is_match(s) => screen = screen.div_euclid(10),
        _ => println!("Unknown format: {instr}"),
    }

    if screen > 9999 {
        screen = old_screen;
    }

    screen
}

pub fn solve(_input: &str) -> String {
    let instructions = _input.split(' ').collect::<Vec<&str>>();

    let mut all_nums: HashSet<i32> = HashSet::new();

    let mut queue: Vec<i32> = vec![0];

    while !queue.is_empty() {
        let curr = queue[0];
        queue = queue[1..].to_vec();

        for button in instructions.iter() {
            let new_val = apply_instruction(button, curr);
            if !all_nums.contains(&new_val) {
                all_nums.insert(new_val);
                queue.push(new_val);
            };
        }
    }

    all_nums.iter().sum::<i32>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "35332647");
    }
}
