use crate::direction::Direction;
use crate::size::Size;

pub(crate) struct Box {
    name: &'static str,
    size: Size,
    direction: Direction,
    children: Vec<Box>,
}

impl Box {
    fn new(
        name: &'static str,
        size: Size,
        direction: Direction,
        children: impl Into<Vec<Box>>,
    ) -> Self {
        Self {
            name,
            size,
            direction,
            children: children.into(),
        }
    }
}
