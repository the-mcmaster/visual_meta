use std::ops::Add;

use super::{Displacement, Point};

impl Add for Displacement {
    type Output = Displacement;

    fn add(self, rhs: Self) -> Self::Output {
        let Displacement(x_1, y_1) = self;
        let Displacement(x_2, y_2) = rhs;
        Displacement(x_1 + x_2, y_1 + y_2)
    }
}
impl From<(Point, Point)> for Displacement {
    fn from((old_point, new_point): (Point, Point)) -> Self {
        let Point(d_x, d_y) = new_point - old_point;
        Displacement(d_x, d_y)
    }
}