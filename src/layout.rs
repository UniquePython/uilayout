use crate::computed_size::ComputedSize;
use crate::position::Position;
use crate::style::Style;

#[derive(Debug, Clone)]
pub(crate) struct Layout {
    style: Style,
    position: Position,
    size: ComputedSize,
    children: Vec<Layout>,
}

impl Layout {
    pub(crate) fn new(
        style: Style,
        position: Position,
        size: ComputedSize,
        children: impl Into<Vec<Layout>>,
    ) -> Self {
        Self {
            style,
            position,
            size,
            children: children.into(),
        }
    }

    pub(crate) fn style(&self) -> Style {
        self.style
    }

    pub(crate) fn position(&self) -> Position {
        self.position
    }

    pub(crate) fn size(&self) -> ComputedSize {
        self.size
    }

    pub(crate) fn children(&self) -> &[Layout] {
        self.children.as_slice()
    }
}
