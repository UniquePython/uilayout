#[derive(Debug, Clone, Copy)]
pub enum SizeKind {
    Constant(usize),
    Grow,
}

impl From<usize> for SizeKind {
    fn from(value: usize) -> Self {
        Self::Constant(value)
    }
}
