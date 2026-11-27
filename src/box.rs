use crate::boxid::BoxId;
use crate::position::Position;
use crate::size::Size;

pub(crate) struct Box {
    id: BoxId,
    position: Position,
    size: Size,
}

impl Box {
    pub(crate) fn new(id: BoxId, position: Position, size: Size) -> Self {
        Self { id, position, size }
    }
}
