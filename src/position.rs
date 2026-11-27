pub(crate) struct Position {
    x: usize,
    y: usize,
}

impl Position {
    pub(crate) fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}
