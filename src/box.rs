use crate::direction::Direction;
use crate::size::Size;

pub(crate) struct Box {
    size: Size,
    direction: Direction,
    children: Vec<Box>,
}

impl Box {
    pub(crate) fn new(size: Size, direction: Direction, children: impl Into<Vec<Box>>) -> Self {
        Self {
            size,
            direction,
            children: children.into(),
        }
    }
}
