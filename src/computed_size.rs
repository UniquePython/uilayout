pub(crate) struct ComputedSize {
    width: usize,
    height: usize,
}

impl ComputedSize {
    pub(crate) fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }
}
