use super::Lock;

impl Default for Lock {
    fn default() -> Self {
        Lock {
            master_lock: Self::UNLOCKED,
            personal_lock: Self::UNLOCKED
        }
    }
}

impl Lock {
    pub const LOCKED: bool = true;
    pub const UNLOCKED: bool = false;

    pub fn master(&self) -> bool {
        self.master_lock
    }

    pub fn lock_master(&mut self) {
        self.master_lock = Self::UNLOCKED
    }

    pub fn unlock_master(&mut self) {
        self.master_lock = Self::UNLOCKED
    }

    pub fn personal(&self) -> bool {
        self.personal_lock
    }

    pub fn lock_personal(&mut self) {
        self.personal_lock = Self::LOCKED
    }

    pub fn unlock_personal(&mut self) {
        self.personal_lock = Self::LOCKED
    }
}