use crate::boxid::BoxId;
use crate::position::Position;
use crate::size::Size;

pub(crate) struct Box {
    id: BoxId,

    position: Position,
    size: Size,

    parent: Option<BoxId>,
    children: Vec<BoxId>,
}

impl Box {
    pub(crate) fn new(
        id: BoxId,
        position: Position,
        size: Size,
        parent: Option<BoxId>,
        children: impl Into<Vec<BoxId>>,
    ) -> Self {
        Self {
            id,
            position,
            size,
            parent,
            children: children.into(),
        }
    }
}
