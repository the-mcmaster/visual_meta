use crate::geometry::Point;

pub mod lock;
//pub mod textbox;
pub mod drop_down;

pub struct Lock {
    master_lock: bool,
    personal_lock: bool,

    position: Point,
    round_factor: f64,
    width: f64,
    height: f64,
}

#[allow(unused)]
pub struct Textbox {
    /// The contexts of the text box
    text: String,

    // These two fields are the character count, not byte count
    /// The number of characters the text view is from the left
    left_pad: usize,
    /// The number of characters after the left_pad. This is `None` when the box
    /// is unselected.
    cursor: Option<usize>,

    position: Point,

    height: f64,
    width: f64,
    round_factor: f64
}

pub trait FromIndex {
    fn from_index(index: usize) -> Self;
}

pub trait AsIndex {
    fn as_index(&self) -> usize;
}

pub struct DropDown<T>
where
    T: Clone + FromIndex + AsIndex
{
    selected: T,
    position: Point,
    expand: bool,
    width: f64,
    height: f64,
}