#[derive(Debug, Default)]
pub struct IdProducer {
    current: usize
}
impl IdProducer {
    /// Purposely skips over `0`
    /// An id of `0` is undefined behavior by defintion,
    /// and is left to the implementer as a `marker` id
    pub fn next(&mut self) -> Id {
        self.current += 1;
        unsafe{Id::new(self.current)}
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Id(usize);

impl Id {
    pub fn unwrap(self) -> usize {
        self.0
    }

    pub unsafe fn new(id: usize) -> Self {
        Id(id)
    }
}