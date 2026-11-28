#[derive(Debug, Clone, Copy)]
pub(crate) struct Position {
    x: usize,
    y: usize,
}

impl Position {
    pub(crate) fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub(crate) fn x(&self) -> usize {
        self.x
    }

    pub(crate) fn y(&self) -> usize {
        self.y
    }
}
