use crate::object::{id::Id, object_type::Punctuation, Lockable, Object};

impl Lockable for Punctuation {
    fn parent_locked(&self) -> Option<Id> {
        if self.state_lock.master_locked() || self.state_lock.personal_locked() {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn child_locked(&self) -> Option<Id> {
        None
    }

    fn lock_personal(&mut self) {
        self.state_lock.lock_personal()
    }

    fn unlock_personal(&mut self) {
        self.state_lock.unlock_personal()
    }

    fn lock_master(&mut self) {
        self.state_lock.lock_master()
    }

    fn unlock_master(&mut self) {
        self.state_lock.unlock_master()
    }

    fn master_locked(&self) -> bool {
        self.state_lock.master_locked()
    }

    fn personal_locked(&self) -> bool {
        self.state_lock.personal_locked()
    }
}