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
            let lock_size = literal.to_style().state_lock_size();
            literal.state_lock.set_size(lock_size);

            let state_lock_position = literal.to_style().state_lock_position();
            literal.state_lock.set_position(state_lock_position);
        }

        literal
    }
}