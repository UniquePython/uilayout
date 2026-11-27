use crate::direction::Direction;
use crate::position::Position;
use crate::size::Size;

pub(crate) struct Box {
    position: Position,
    size: Size,
    direction: Direction,
    children: Vec<Box>,
}

impl Box {
    pub(crate) fn new(
        position: Position,
        size: Size,
        direction: Direction,
        children: impl Into<Vec<Box>>,
    ) -> Self {
        Self {
            position,
            size,
            direction,
            children: children.into(),
        }
    }
}
