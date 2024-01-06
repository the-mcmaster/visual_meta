pub mod lock;

pub struct Lock {
    master_lock: bool,
    personal_lock: bool,
}