use crate::computed_size::ComputedSize;
use crate::position::Position;

pub(crate) struct Layout {
    position: Position,
    size: ComputedSize,
    children: Vec<Layout>,
}

impl Layout {
    pub(crate) fn new(
        position: Position,
        size: ComputedSize,
        children: impl Into<Vec<Layout>>,
    ) -> Self {
        Self {
            position,
            size,
            children: children.into(),
        }
    }
}
