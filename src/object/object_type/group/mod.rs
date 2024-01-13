use std::slice::{Iter, IterMut};

pub mod draw;
pub mod movement;
pub mod hitbox;
pub mod lockable;
pub mod object;

use proc_macro2::Delimiter;

use crate::{
    object::{
        Movement, 
        id::Id, 
        style::ToStyle,
        interactables::{Lock, DropDown}
    },
    geometry::{Point, Displacement}
};

use super::{ObjectType, Group};

impl Group {
    pub fn new(id: Id) -> Self {
        let mut group = Group {
            id: id.unwrap(),
            position: Point(0.0, 0.0),
            inner: vec![],
            state_lock: Lock::default(),
            delimiter: DropDown::<Delimiter>::default(),
        };
        
        // size and position the lock correctly
        {
            let style = group.to_style();
            
            let state_lock_width = style.state_lock_width();
            let state_lock_height = style.state_lock_height();

            group.state_lock.set_width(state_lock_width);
            group.state_lock.set_height(state_lock_height);

            let state_lock_position = group.to_style().state_lock_position();
            group.state_lock.set_position(state_lock_position);
        }

        // size and position the delimiter option list correctly
        {
            let style = group.to_style();

            let delimiter_height = style.delimiter_height();
            let delimiter_width = style.delimiter_width();

            let delimiter_lock_position = style.delimiter_list_position();

            group.delimiter.set_height(delimiter_height);
            group.delimiter.set_width(delimiter_width);
            group.delimiter.set_position(delimiter_lock_position);
        }
        
        group
    }

    pub fn iter(&self) -> Iter<'_, ObjectType> {
        self.inner.iter()
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, ObjectType> {
        self.inner.iter_mut()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn first(&self) -> Option<&ObjectType> {
        self.inner.first()
    }

    pub fn last(&self) -> Option<&ObjectType> {
        self.inner.last()
    }
}
impl Group {
    pub(super) fn within_upper(&self, position: Point) -> bool {
        let style = self.to_style();
        
        let upper_width = style.upper_width();
        let upper_height = style.upper_height();

        let Point(x, y) = position;
        let Point(x_1, y_1) = self.anchor_position();
        let Point(x_2, y_2) = self.anchor_position() + Displacement(upper_width, upper_height);

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        within_x && within_y
    }

    pub(super) fn within_side(&self, position: Point) -> bool {
        let style = self.to_style();
        
        let side_width = style.side_width();
        let upper_height = style.upper_height();
        let inner_height = style.inner_height();

        let Point(x, y) = position;
        let Point(x_1, y_1) = self.anchor_position() + Displacement(0.0, upper_height);
        let Point(x_2, y_2) = self.anchor_position() + Displacement(side_width, upper_height + inner_height);

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        within_x && within_y
    }

    pub(super) fn within_lower(&self, position: Point) -> bool {
        let style = self.to_style();
        
        let lower_width = style.lower_width();
        let upper_height = style.upper_height();
        let inner_height = style.inner_height();
        let lower_height = style.lower_height();

        let Point(x, y) = position;

        let Point(x_1, y_1) = self.anchor_position() + Displacement(0.0, upper_height + inner_height);
        let Point(x_2, y_2) = self.anchor_position() + Displacement(lower_width, upper_height + inner_height + lower_height);

        let within_x = x_1 <= x && x < x_2;
        let within_y = y_1 <= y && y < y_2;

        within_x && within_y
    }
}