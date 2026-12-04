use rayon::iter::{ParallelBridge, ParallelIterator};

pub fn run(input: String) -> (String, String) {
    let lines = input.lines();
    let mut p1 = 0;
    let p2line = input.lines().collect::<String>();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }

        'outer: for len in 1..=line.len() {
            for sub in line
                .as_bytes()
                .windows(len)
                .filter_map(|b| std::str::from_utf8(b).ok())
            {
                if instruction_produces_target(sub, line) {
                    p1 += len;

                    break 'outer;
                }
            }
        }
    }
    let mut p2 = p2line.len();
    for len in 1..=p2 {
        let res = p2line
            .as_bytes()
            .windows(len)
            .par_bridge()
            .filter_map(|b| std::str::from_utf8(b).ok())
            .map(|sub| {
                if instruction_produces_target(sub, &p2line) {
                    len
                } else {
                    p2line.len()
                }
            })
            .min()
            .unwrap();
        if res < p2 {
            p2 = res;
            break;
        }
    }

    (format!("{p1}"), format!("{p2}"))
}

fn instruction_produces_target(instruction: &str, target: &str) -> bool {
    let mut instruction: Vec<char> = instruction.chars().collect();
    for (index, char) in target.chars().enumerate() {
        if char == '?' {
            continue;
        }
        let index_mod = index % instruction.len();
        if instruction[index_mod] == '?' {
            instruction[index_mod] = char;
        } else if char != instruction[index_mod] {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    const INPUT1: &str = indoc! {"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
        "};

    const INPUT2: &str = indoc! {"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
    };

    #[test]
    fn works() {
        assert_eq!(run(INPUT1.to_owned()), ("16".to_owned(), "48".to_owned()));
        assert_eq!(run(INPUT2.to_owned()), ("31".to_owned(), "16".to_owned()));
    }
}
