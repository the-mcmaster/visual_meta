mod draw;
mod movement;
mod hitbox;
mod lockable;
mod object;

use crate::{
    geometry::Point,
    object::{
        id::Id,
        interactables::Lock, style::ToStyle, Movement,
    }
};

use super::Punctuation;

impl Punctuation {
    pub fn new(id: Id) -> Self {
        let mut punctuation = Punctuation {
            id: id.unwrap(),
            position: Point(0.0, 0.0),
            state_lock: Lock::default()
        };

        // size and position the lock correctly
        {
            let lock_size = punctuation.to_style().state_lock_size();
            punctuation.state_lock.set_size(lock_size);

            let state_lock_position = punctuation.to_style().state_lock_position();
            punctuation.state_lock.set_position(state_lock_position);
        }

        punctuation
    }
}

