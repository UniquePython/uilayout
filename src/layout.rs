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

    pub(crate) const fn style(&self) -> Style {
        self.style
    }

    pub(crate) const fn position(&self) -> Position {
        self.position
    }

    pub(crate) const fn size(&self) -> ComputedSize {
        self.size
    }

    pub(crate) const fn children(&self) -> &[Layout] {
        self.children.as_slice()
    }
}
