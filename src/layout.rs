//! The result of laying out a container tree.

use crate::computed_size::ComputedSize;
use crate::position::Position;
use crate::style::Style;

/// A container after layout: its final position and size, with its children's
/// layouts nested inside.
///
/// This is the computed counterpart of [`Container`](crate::Container). A
/// `Container` says what was *asked for* (constant or grow), while a `Layout`
/// says what was *decided*: a concrete [`Position`] and [`ComputedSize`]. The
/// layout tree has exactly the same shape as the container tree it came from:
/// every container has one layout, and its children's layouts appear in the
/// same order as the children themselves.
///
/// Positions are **absolute**. A node's position is measured from the top-left
/// corner of the scene, not from its parent, so a node can be drawn without
/// looking at any of its ancestors.
///
/// Only what drawing needs is kept. In particular, the container's name is
/// not stored, since it is only used in error messages.
///
/// This type is internal. [`Scene::commands`](crate::Scene::commands) builds a
/// `Layout`, turns it into [`DrawCommand`](crate::DrawCommand)s, and discards
/// it.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    /// The visual style, copied from the container.
    style: Style,

    /// The absolute position of this node's top-left corner.
    position: Position,

    /// The final width and height of this node.
    size: ComputedSize,

    /// The layouts of this node's children, in declaration order.
    children: Vec<Layout>,
}

impl Layout {
    /// Creates a layout node from its parts.
    ///
    /// `children` can be anything that converts into a `Vec<Layout>`, such as
    /// a `Vec` or an array.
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

    /// Returns the visual style.
    pub(crate) const fn style(&self) -> Style {
        self.style
    }

    /// Returns the absolute position of the node's top-left corner.
    pub(crate) const fn position(&self) -> Position {
        self.position
    }

    /// Returns the final width and height of the node.
    pub(crate) const fn size(&self) -> ComputedSize {
        self.size
    }

    /// Returns the layouts of the node's children, in declaration order.
    pub(crate) const fn children(&self) -> &[Layout] {
        self.children.as_slice()
    }
}
