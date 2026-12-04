use std::collections::HashMap;

pub fn solve(_input: &str) -> String {
    let transition = HashMap::from([
        (
            'r',
            HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]),
        ),
        (
            'o',
            HashMap::from([('r', 5), ('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4)]),
        ),
        (
            'y',
            HashMap::from([('r', 4), ('o', 5), ('y', 6), ('g', 1), ('b', 2), ('v', 3)]),
        ),
        (
            'g',
            HashMap::from([('r', 3), ('o', 4), ('y', 5), ('g', 6), ('b', 1), ('v', 2)]),
        ),
        (
            'b',
            HashMap::from([('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6), ('v', 1)]),
        ),
        (
            'v',
            HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]),
        ),
    ]);
    let mut counter: HashMap<char, i32> = HashMap::new();

    for c in _input.chars() {
        *counter.entry(c).or_insert(0) += 1;
    }
    let mut position = 'r';
    let mut new_chain = String::new();

    while !counter.is_empty() {
        let row = &transition[&position];
        let furthest = counter.keys().copied().max_by_key(|k| row[k]).unwrap();

        let count = counter.remove(&furthest).unwrap();
        new_chain.extend(std::iter::repeat_n(furthest, count as usize));
        counter.remove(&furthest);
        position = furthest;
    }

    position = 'r';
    let mut total = 0;

    for new_pos in new_chain.chars() {
        total += transition.get(&position).unwrap().get(&new_pos).unwrap();
        position = new_pos;
    }

    total.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "vrvbvg";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE), "33");
    }
}
