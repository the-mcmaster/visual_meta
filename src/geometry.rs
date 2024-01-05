use std::ops::{Add, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Displacement(pub f64, pub f64);
impl Add for Displacement {
    type Output = Displacement;

    fn add(self, rhs: Self) -> Self::Output {
        let Displacement(x_1, y_1) = self;
        let Displacement(x_2, y_2) = rhs;
        Displacement(x_1 + x_2, y_1 + y_2)
    }
}
impl From<(Point, Point)> for Displacement {
    fn from((point_1, point_2): (Point, Point)) -> Self {
        let Point(d_x, d_y) = point_2 - point_1;
        Displacement(d_x, d_y)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Point(pub f64, pub f64);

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