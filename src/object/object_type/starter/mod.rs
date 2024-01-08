mod draw;
mod movement;
mod hitbox;
mod lockable;
mod object;

use std::slice::{Iter, IterMut};

use crate::{
    object::{
        id::Id, 
        interactables::Lock
    },
    geometry::Point
};

use super::{Starter, ObjectType};

impl Starter {

    pub fn new(id: Id) -> Starter {
        let id = id.unwrap();

        Starter {
            id,
            position: Point(0.0, 0.0),
            inner: vec![],
            state_lock: Lock::default()
        }
    }

    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    fn iter(&self) -> Iter<'_, ObjectType> {
        self.inner.iter()
    }

    fn iter_mut(&mut self) -> IterMut<'_, ObjectType> {
        self.inner.iter_mut()
    }
}