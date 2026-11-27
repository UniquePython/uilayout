#[derive(Clone)]
pub(crate) struct BoxId(usize);

impl BoxId {
    pub(crate) fn new(value: usize) -> Self {
        Self(value)
    }

    pub(crate) fn value(&self) -> usize {
        self.0
    }
}
