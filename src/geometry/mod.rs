pub mod point;
pub mod displacement;

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Displacement(pub f64, pub f64);

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Point(pub f64, pub f64);