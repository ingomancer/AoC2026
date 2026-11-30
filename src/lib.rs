use std::{
    collections::HashSet,
    ops::{Add, Div, Mul, Sub},
};

use num::{Num, integer::sqrt};

pub fn in_range_inclusive<T: PartialOrd>(val: &T, start: &T, stop: &T) -> bool {
    val >= start && val <= stop
}

// [a.0,a.1] + [b.0,b.1] = [a.0 + b.0, a.1 + b.1]
pub fn add_tuple<T: Add<Output = T>>(a: (T, T), b: (T, T)) -> (T, T) {
    (a.0 + b.0, a.1 + b.1)
}

// [a.0,a.1] * [b.0,b.1] = [a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0]
pub fn mul_tuple<T: Mul<Output = T> + Sub<Output = T> + Add<Output = T> + Copy>(
    a: (T, T),
    b: (T, T),
) -> (T, T) {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

// [a.0,a.1] / [b.0,b.1] = [a.0 / b.0, a.1 / b.1]
pub fn div_tupl<T: Div<Output = T>>(a: (T, T), b: (T, T)) -> (T, T) {
    (a.0 / b.0, a.1 / b.1)
}

pub struct Clamped<T: Num + PartialOrd + Copy> {
    inner: T,
    lower: T,
    upper: T,
}

impl<T: Num + PartialOrd + Copy> Clamped<T> {
    pub fn new(inner: T, lower: T, upper: T) -> Clamped<T> {
        Clamped {
            inner,
            lower,
            upper,
        }
    }

    pub fn get(self) -> T {
        self.inner
    }
}

impl<T: Num + PartialOrd + Copy> Add<T> for Clamped<T> {
    type Output = Self;

    fn add(self, rhs: T) -> Self::Output {
        let mut new = self.inner + rhs;
        if new > self.upper {
            new = self.upper
        }
        if new < self.lower {
            new = self.lower
        }
        Clamped { inner: new, ..self }
    }
}

impl<T: Num + PartialOrd + Copy> Add for Clamped<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self + rhs.inner
    }
}

impl<T: Num + PartialOrd + Copy> Sub<T> for Clamped<T> {
    type Output = Self;

    fn sub(self, rhs: T) -> Self::Output {
        let mut new = self.inner - rhs;
        if new > self.upper {
            new = self.upper
        }
        if new < self.lower {
            new = self.lower
        }
        Clamped { inner: new, ..self }
    }
}

impl<T: Num + PartialOrd + Copy> Sub for Clamped<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self - rhs.inner
    }
}

pub fn count_neighbours(pos: &(i32, i32), grid: &HashSet<(i32, i32)>) -> i32 {
    let directions: Vec<(i32, i32)> = vec![
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
        (1, 0),
        (-1, 0),
    ];
    let mut count = 0;
    for neighbour in directions {
        if grid.contains(&(pos.0 + neighbour.0, pos.1 + neighbour.1)) {
            count += 1;
        }
    }
    count
}

pub fn distance_euc(p1: &[i64], p2: &[i64]) -> i64 {
    sqrt((p1[0] - p2[0]).pow(2) + (p1[1] - p2[1]).pow(2) + (p1[2] - p2[2]).pow(2))
}
