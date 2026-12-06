use itertools::Itertools;
use std::collections::HashSet;

use regex::Regex;

pub fn solve(_input: &str) -> String {
    let instructions = _input.split(' ').collect::<Vec<&str>>();

    let reg_press = Regex::new(r"^\[(.{1})\]$").unwrap();
    let multiply = Regex::new(r"^\[\*(.*)\]$").unwrap();
    let divide = Regex::new(r"^\[\/(.*)\]$").unwrap();
    let replace = Regex::new(r"^\[(.*)->(.*)]$").unwrap();
    let oct = Regex::new(r"^\[oct]$").unwrap();
    let bksp = Regex::new(r"^\[bksp]$").unwrap();

    let mut all_nums: HashSet<i32> = HashSet::new();

    for step in 0..4 {
        for combo in std::iter::repeat_n(instructions.clone(), step)
            .multi_cartesian_product()
            .collect::<Vec<Vec<&str>>>()
        {
            let mut screen = 0;
            for instr in combo {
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
                    s if oct.is_match(s) => {
                        screen = format!("{:o}", screen).parse::<i32>().unwrap()
                    }
                    s if bksp.is_match(s) => screen = screen.div_euclid(10),
                    _ => println!("Unknown format: {instr}"),
                }
            }

            all_nums.insert(screen);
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
        assert_eq!(solve(EXAMPLE), "4268");
    }
}
