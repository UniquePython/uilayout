#[derive(Debug, Clone, Copy)]
pub(crate) struct ComputedSize {
    width: usize,
    height: usize,
}

impl ComputedSize {
    pub(crate) fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    pub(crate) fn width(&self) -> usize {
        self.width
    }

    pub(crate) fn height(&self) -> usize {
        self.height
    }
}
