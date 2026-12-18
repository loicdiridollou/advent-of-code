use regex::Regex;

#[derive(Debug)]
struct Instr {
    flip: bool,
    sign: String,
    num: i64,
    condition: bool,
    greater: bool,
    num_condition: i64,
}

impl Instr {
    fn apply(&self, value: i64) -> i64 {
        if (self.condition && self.greater && value < self.num_condition)
            || (self.condition && !self.greater && value > self.num_condition)
        {
            return value;
        }
        if !self.flip {
            if self.sign == "+" {
                value + self.num
            } else {
                value - self.num
            }
        } else {
            if self.sign == "+" {
                self.num + value
            } else {
                self.num - value
            }
        }
    }
    fn rev(&self, value: i64) -> i64 {
        if (self.condition && self.greater && value < self.num_condition)
            || (self.condition && !self.greater && value > self.num_condition)
        {
            return value;
        }
        if !self.flip {
            if self.sign == "+" {
                value + self.num
            } else {
                value - self.num
            }
        } else {
            if self.sign == "+" {
                self.num + value
            } else {
                self.num - value
            }
        }
    }
}

pub fn solve(_input: &str) -> String {
    let expression_uncond = Regex::new(r"^acc = (.+) ([+-]) (.+)$").unwrap();
    let expression_cond = Regex::new(r"^acc = (.+) ([+-]) (.+)( if acc ([<>]) (.+))$").unwrap();
    let mut instructions: Vec<Instr> = vec![];

    for line in _input.lines() {
        if let Some(capture) = expression_cond.captures(line) {
            instructions.push(Instr {
                flip: capture[1] != *"acc",
                sign: capture[2].to_string(),
                num: {
                    if capture[1] == *"acc" {
                        capture[3].parse::<i64>().unwrap()
                    } else {
                        capture[1].parse::<i64>().unwrap()
                    }
                },
                condition: true,
                greater: &capture[5] == ">",
                num_condition: capture[6].parse::<i64>().unwrap(),
            })
        } else if let Some(capture) = expression_uncond.captures(line) {
            instructions.push(Instr {
                flip: capture[1] != *"acc",
                sign: capture[2].to_string(),
                num: {
                    if capture[1] == *"acc" {
                        capture[3].parse::<i64>().unwrap()
                    } else {
                        capture[1].parse::<i64>().unwrap()
                    }
                },
                condition: false,
                greater: false,
                num_condition: 0,
            })
        }
    }

    let mut value = vec![(2026,)];
    for instr in instructions.iter().rev() {
        value = instr.apply(value);
    }

    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "40");
    }
}
