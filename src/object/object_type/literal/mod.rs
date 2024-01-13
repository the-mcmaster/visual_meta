mod draw;
mod movement;
mod hitbox;
mod lockable;
mod object;

use crate::{
    geometry::Point, 
    object::{
        id::Id, 
        interactables::Lock,
        Movement,
        style::ToStyle
    }
};

use super::Literal;

impl Literal {
    pub fn new(id: Id) -> Self {
        let mut literal = Literal {
            id: id.unwrap(),
            position: Point(0.0, 0.0),
            state_lock: Lock::default()
        };

        // size and position the lock correctly
        {
            let style = literal.to_style();
            let state_lock_width = style.state_lock_width();
            let state_lock_height = style.state_lock_height();
            literal.state_lock.set_width(state_lock_width);
            literal.state_lock.set_height(state_lock_height);

            let state_lock_position = literal.to_style().state_lock_position();
            literal.state_lock.set_position(state_lock_position);
        }

        literal
    }
}