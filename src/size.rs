pub(crate) struct Size {
    width: usize,
    height: usize,
}

impl Size {
    pub(crate) fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}
