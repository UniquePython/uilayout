use crate::direction::Direction;
use crate::size::Size;

pub(crate) struct Container {
    name: &'static str,
    size: Size,
    direction: Direction,
    children: Vec<Container>,
}

impl Container {
    fn new(
        name: &'static str,
        size: Size,
        direction: Direction,
        children: impl Into<Vec<Container>>,
    ) -> Self {
        Self {
            name,
            size,
            direction,
            children: children.into(),
        }
    }
}
