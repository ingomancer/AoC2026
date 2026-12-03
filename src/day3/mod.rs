use std::collections::HashSet;

use indexmap::IndexSet;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

pub fn run(input: String) -> (String, String) {
    let mut trees = IndexSet::new();
    for (y, line) in input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .rev()
        .enumerate()
    {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                trees.insert((x as i32, y as i32));
            }
        }
    }
    let (p1, p2) = trees
        .par_iter()
        .enumerate()
        .map(|(count, tree)| {
            let mut p2squares = HashSet::new();
            let mut squares = HashSet::new();
            // For every tree, make a pair with every other tree (skipping the ones we've already done)
            for other in trees.iter().skip(count + 1) {
                // For every pair: If they are possible square corners
                if other.0.abs_diff(tree.0) == other.1.abs_diff(tree.1) {
                    // Calculate the other two corners of said square

                    let (corner1, corner2) = ((tree.0, other.1), (other.0, tree.1));
                    let mut square = vec![*tree, *other, corner1, corner2];
                    square.sort();
                    // If they are both trees, add the square!
                    if trees.contains(&corner1) && trees.contains(&corner2) {
                        squares.insert(square.clone());
                        p2squares.insert(square);
                    }
                }

                let center = (
                    (tree.0 + other.0) as f32 / 2.,
                    (tree.1 + other.1) as f32 / 2.0,
                );
                let diag = (
                    (tree.0 - other.0) as f32 / 2.,
                    (tree.1 - other.1) as f32 / 2.,
                );

                let (corner1, corner2) = (
                    ((center.0 - diag.1), (center.1 + diag.0)),
                    ((center.0 + diag.1), (center.1 - diag.0)),
                );
                if corner1.0.fract() == 0.0
                    && corner1.1.fract() == 0.0
                    && corner2.0.fract() == 0.0
                    && corner2.1.fract() == 0.0
                {
                    let (corner1, corner2) = (
                        (corner1.0 as i32, corner1.1 as i32),
                        (corner2.0 as i32, corner2.1 as i32),
                    );
                    let mut square = vec![*tree, *other, corner1, corner2];
                    square.sort();
                    if trees.contains(&corner1) && trees.contains(&corner2) {
                        p2squares.insert(square);
                    }
                }
            }
            (squares, p2squares)
        })
        .reduce(
            || (HashSet::new(), HashSet::new()),
            |mut acc, e| {
                acc.0.extend(e.0);
                acc.1.extend(e.1);
                acc
            },
        );
    (format!("{}", p1.len()), format!("{}", p2.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works() {
        assert_eq!(
            run({
                "
#...#
.....
.....
.....
#...#"
            }
            .to_owned()),
            ("1".to_owned(), "1".to_owned())
        );
        assert_eq!(
            run({
                "
....#..
.......
#......
.......
......#
.......
..#...."
            }
            .to_owned()),
            ("0".to_owned(), "1".to_owned())
        );
        assert_eq!(
            run({
                "
#.###
.##.#
##.##
.#.#.
.##.#"
            }
            .to_owned()),
            ("1".to_owned(), "5".to_owned())
        );
        assert_eq!(
            run({
                "
#######
#######
#######
#######
#######
#######
#######"
            }
            .to_owned()),
            ("91".to_owned(), "196".to_owned())
        );
    }
}
