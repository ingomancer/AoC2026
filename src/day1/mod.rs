use std::collections::HashMap;

pub fn run(input: String) -> (String, String) {
    let lines = input.lines();
    let mut ids = HashMap::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let id = line
            .parse::<u32>()
            .expect("All lines should be valid numbers");
        ids.entry(id).and_modify(|id| *id += 1).or_insert(1u32);
    }
    let mut largest = ids
        .iter()
        .map(|(k, v)| (v, k))
        .collect::<Vec<(&u32, &u32)>>();
    largest.sort();
    let part1 = largest.pop().unwrap().1 * largest.pop().unwrap().1 * largest.pop().unwrap().1;
    let part2 = largest[0].1 * largest[1].1 * largest[2].1;
    (format!("{part1}"), format!("{part2}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const INPUT: &str = indoc! {"
57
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
76
        "};

    #[test]
    fn works() {
        assert_eq!(
            run(INPUT.to_owned()),
            ("186276".to_owned(), "193050".to_owned())
        );
    }
}
