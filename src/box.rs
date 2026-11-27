use crate::position::Position;
use crate::size::Size;

pub(crate) struct Box {
    position: Position,
    size: Size,
}

impl Box {
    pub(crate) fn new(position: Position, size: Size) -> Self {
        Self { position, size }
    }
}
