use std::collections::HashMap;

pub fn run(input: String) -> (String, String) {
    let order = {
        let mut order = HashMap::new();
        order.insert('o', 1);
        order.insert('y', 2);
        order.insert('g', 3);
        order.insert('b', 4);
        order.insert('v', 5);
        order.insert('r', 6);
        order
    };
    let mut prog: Vec<char> = input.chars().collect();
    let p1 = run_prog(&order, &prog);

    prog.sort_by(|a, b| order[b].cmp(&order[a]));
    let p2 = run_prog(&order, &prog);
    (format!("{p1}"), format!("{p2}"))
}

fn run_prog(order: &HashMap<char, i32>, prog: &[char]) -> i32 {
    let mut distance = 0;
    let mut pos = 'r';

    for target in prog.iter() {
        if order[&pos] < order[target] {
            distance += order[target] - order[&pos];
        } else {
            distance += 6 - order[&pos] + order[target];
        }
        pos = *target;
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        assert_eq!(run("obbvb".to_owned()).0, "16".to_owned());
        assert_eq!(run("roygbv".to_owned()).0, "11".to_owned());
        assert_eq!(run("vbgyor".to_owned()).0, "30".to_owned());
        assert_eq!(run("vvvvvv".to_owned()).0, "35".to_owned());
        assert_eq!(run("rybryb".to_owned()).1, "32".to_owned());
        assert_eq!(run("vrvbvg".to_owned()).1, "33".to_owned());
        assert_eq!(run("groovyyoyo".to_owned()).1, "55".to_owned());
        assert_eq!(run("roygbvroygbvroygbv".to_owned()).1, "103".to_owned());
    }
}
