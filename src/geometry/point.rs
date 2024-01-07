use std::ops::{Add, Sub};

use super::{Point, Displacement};

impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        let Point(x_1, y_1) = self;
        let Point(x_2, y_2) = rhs;
        Point(x_1 + x_2, y_1 + y_2)
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        let Point(x_1, y_1) = self;
        let Point(x_2, y_2) = rhs;
        Point(x_1 - x_2, y_1 - y_2)
    }
}

impl Add<Displacement> for Point {
    type Output = Point;

    fn add(self, rhs: Displacement) -> Self::Output {
        let Point(x, y) = self;
        let Displacement(dx, dy) = rhs;
        Point(x + dx, y + dy)
    }
}