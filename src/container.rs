use crate::direction::Direction;
use crate::size::Size;

pub(crate) struct Container {
    name: &'static str,
    size: Size,
    direction: Direction,
    children: Vec<Container>,
}

impl Container {
    pub(crate) fn new(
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

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(crate) fn size(&self) -> Size {
        self.size
    }

    pub(crate) fn direction(&self) -> Direction {
        self.direction
    }

    pub(crate) fn children(&self) -> &[Container] {
        self.children.as_slice()
    }
}
