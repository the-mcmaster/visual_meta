use std::slice::{Iter, IterMut};

pub mod draw;
pub mod movement;
pub mod hitbox;
pub mod lockable;
pub mod object;

use crate::{
    geometry::{
        Point, 
        Displacement
    },
    object::{
        Object, 
        Hitbox, 
        Movement, 
        id::Id, 
        style::ToStyle,
        interactables::Lock
    }
};

use super::{ObjectType, Group};

impl Group {
    pub fn new(id: Id) -> Self {
        let mut group = Group {
            id: id.unwrap(),
            position: Point(0.0, 0.0),
            inner: vec![],
            state_lock: Lock::default()
        };
        
        // size and position the lock correctly
        {
            let lock_size = group.to_style().state_lock_size();
            group.state_lock.set_size(lock_size);

            let state_lock_position = group.to_style().state_lock_position();
            group.state_lock.set_position(state_lock_position);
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
