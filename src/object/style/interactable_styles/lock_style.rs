use crate::object::{style::{ToStyle, LockStyle}, interactables::Lock};

impl<'s> ToStyle for &'s Lock {
    type Style = LockStyle<'s>;

    fn to_style(self) -> Self::Style {
        LockStyle::from(self)
    }
}

impl<'s> From<&'s Lock> for LockStyle<'s> {
    fn from(lock: &'s Lock) -> Self {
        LockStyle {
            lock
        }
    }
}

impl<'s> LockStyle<'s> {
    /// Returns an emoji of the locked state.
    /// 
    /// If it is locked by master, then just a
    /// lock will be there.
    /// 
    /// If it is personally locked only,
    /// then a lock with a key, indicating that it can
    /// unlock itself.
    /// 
    /// If nothing is locked, then just an unlocked symbol.
    pub fn symbol(&self) -> &str {
        if self.lock.master_locked() {
            "🔒"
        } else if self.lock.personal_locked() {
            "🔐"
        } else {
            "🔓"
        }
    }

    pub fn symbol_color(&self) -> &str {
        const UNLOCKED: &str = "#cccccc";
        const MASTER_LOCKED: &str = "#444444";
        const PERSONAL_LOCKED: &str = "cc0000";

        if self.lock.master_locked() {
            MASTER_LOCKED
        } else if self.lock.personal_locked() {
            PERSONAL_LOCKED
        } else {
            UNLOCKED
        }
    }

    pub fn fill_color(&self) -> &str {
        "#222222"
    }

    pub fn outline_color(&self) -> &str {
        "#444444"
    }

    pub fn font_size(&self) -> usize {
        const MINIMUM_SIZE: usize = 1;

        let font_size = format!("{:.0}", self.lock.size().abs() * 0.8)
            .parse::<usize>()
            .unwrap();

        if MINIMUM_SIZE <= font_size {
            return font_size
        } else {
            return MINIMUM_SIZE;
        }
    }

    pub fn font_style(&self) -> String {
        let font_size = self.font_size();

        format!("{}px Arial", font_size)
    }
}