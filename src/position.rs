#[derive(Debug, Clone, Copy)]
pub(crate) struct Position {
    x: usize,
    y: usize,
}

impl Position {
    pub(crate) const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub(crate) const fn x(&self) -> usize {
        self.x
    }

    pub(crate) const fn y(&self) -> usize {
        self.y
    }
}
