use crate::{object::{object_type::{ObjectType, Punctuation}, id::Id, Object, Lockable, Hitbox}, geometry::Point};

impl Object for Punctuation {
    unsafe fn id(&self) -> Id {
        unsafe{ Id::new(self.id) }
    }

    fn is_child_id(&self, _id: &Id) -> bool {
        false
    }

    fn insert_into(&mut self, object: ObjectType, _position: Point) -> Option<ObjectType> {
        Some(object)
    }

    fn retrieve(&mut self, _id: Id) -> Option<ObjectType> {
        None
    }

    fn is_singleton(&self) -> bool {
        true
    }

    fn try_action(&mut self, position: Point) -> bool {
        if self.master_locked() {
            return false;
        }
        
        if self.state_lock.is_hit(position).is_some() {
            if self.parent_locked().is_some() {
                self.unlock_personal()
            } else {
                self.lock_personal()
            }
            return true;
        }

        if self.spacing.is_hit(position).is_some() {
            gloo_console::log!("was hit?!");
            if !self.is_locked() {
                self.spacing.action(position);
            } else {
                self.spacing.hide_options()
            }

            return true;
        }

        false
    }
}