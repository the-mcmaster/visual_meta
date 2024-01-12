use crate::object::{id::Id, object_type::Starter, Lockable, Object};

impl Lockable for Starter {
    fn parent_locked(&self) -> Option<Id> {
        if self.state_lock.master_locked() || self.state_lock.personal_locked() {
            Some(unsafe{ self.id() })
        } else {
            None
        }
    }

    fn child_locked(&self) -> Option<Id> {
        self.iter().find_map(|obj| obj.has_locked())
    }

    fn lock_personal(&mut self) {
        self.state_lock.lock_personal();

        self.inner
            .iter_mut()
            .for_each(|obj| obj.lock_master())
    }

    fn unlock_personal(&mut self) {
        self.state_lock.unlock_personal();

        self.inner
            .iter_mut()
            .for_each(|obj| obj.unlock_master())
    }

    fn lock_master(&mut self) {
        self.state_lock.lock_master();

        self.inner
            .iter_mut()
            .for_each(|obj| obj.lock_master())
    }

    fn unlock_master(&mut self) {
        self.state_lock.unlock_master();

        if self.state_lock.personal_locked() {
            return
        }

        self.inner
            .iter_mut()
            .for_each(|obj| obj.unlock_master())
    }

    fn master_locked(&self) -> bool {
        self.state_lock.master_locked()
    }

    fn personal_locked(&self) -> bool {
        self.state_lock.personal_locked()
    }
}