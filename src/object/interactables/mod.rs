use crate::geometry::Point;

pub mod lock;

pub struct Lock {
    master_lock: bool,
    personal_lock: bool,

    position: Point,
    size: f64,
    round_factor: f64,
}