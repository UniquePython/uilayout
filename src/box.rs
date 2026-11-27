use crate::position::Position;
use crate::size::Size;

pub(crate) struct Box {
    position: Position,
    size: Size,
    children: Vec<Box>,
}

impl Box {
    pub(crate) fn new(position: Position, size: Size, children: impl Into<Vec<Box>>) -> Self {
        Self {
            position,
            size,
            children: children.into(),
        }
    }
}
