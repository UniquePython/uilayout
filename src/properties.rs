//! The settings that control how a container is sized and how it arranges its
//! children.

use crate::direction::Direction;
use crate::size::Size;

/// The layout settings of a [`Container`](crate::Container): how big it asks
/// to be, and along which axis it places its children.
///
/// This is separate from [`Style`](crate::Style), which only describes how a
/// container looks. Properties change where things end up; style does not.
///
/// # Examples
///
/// ```
/// use uilayout::{Direction, Properties, Size, SizeKind};
///
/// // A 200-wide column that is as tall as the space allows.
/// let sidebar = Properties::new(Size::new(200, SizeKind::Grow), Direction::Vertical);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Properties {
    /// The size the container asks for, per dimension.
    size: Size,

    /// The axis along which the children are placed.
    direction: Direction,
}

impl Properties {
    /// Creates properties from a requested size and a direction.
    #[must_use]
    pub const fn new(size: Size, direction: Direction) -> Self {
        Self { size, direction }
    }

    /// Returns the size the container asks for.
    pub(crate) const fn size(&self) -> Size {
        self.size
    }

    /// Returns the axis along which the children are placed.
    pub(crate) const fn direction(&self) -> Direction {
        self.direction
    }
}
