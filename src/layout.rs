use crate::computed_size::ComputedSize;
use crate::position::Position;
use crate::style::Style;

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
}
