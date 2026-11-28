#[derive(Debug, Clone, Copy)]
pub(crate) struct ComputedSize {
    width: usize,
    height: usize,
}

impl ComputedSize {
    pub(crate) const fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    pub(crate) const fn width(&self) -> usize {
        self.width
    }

    pub(crate) const fn height(&self) -> usize {
        self.height
    }
}
