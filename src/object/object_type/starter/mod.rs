mod draw;
mod movement;
mod hitbox;
mod lockable;
mod object;

use std::slice::{Iter, IterMut};

use crate::{
    object::{
        id::Id, 
        interactables::Lock, style::ToStyle, Movement
    },
    geometry::Point
};

use super::{Starter, ObjectType};

impl Starter {

    pub fn new(id: Id) -> Starter {
        let id = id.unwrap();

        let mut starter = Starter {
            id,
            position: Point(0.0, 0.0),
            inner: vec![],
            state_lock: Lock::default()
        };

        // size and position the lock correctly
        {
            let lock_size = starter.to_style().state_lock_size();
            starter.state_lock.set_size(lock_size);

            let state_lock_position = starter.to_style().state_lock_position();
            starter.state_lock.set_position(state_lock_position);
        }

        starter
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn iter(&self) -> Iter<'_, ObjectType> {
        self.inner.iter()
    }

    fn iter_mut(&mut self) -> IterMut<'_, ObjectType> {
        self.inner.iter_mut()
    }
}