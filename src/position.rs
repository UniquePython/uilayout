//! A point in the scene's coordinate system.

use crate::axis::Axis;
use crate::layout_error::LayoutError;

/// A point in the scene, measured from its top-left corner.
///
/// `x` grows rightward and `y` grows downward, so `(0, 0)` is the top-left
/// corner. The coordinates are unsigned: nothing in a layout is ever placed to
/// the left of or above the origin.
///
/// Units are unspecified: pixels, terminal cells, or whatever your renderer
/// uses.
///
/// During layout, a `Position` marks the top-left corner of a container. The
/// root container is placed at `(0, 0)`, and each child is placed relative to
/// its parent's position.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Position {
    /// Distance from the left edge of the scene.
    x: usize,

    /// Distance from the top edge of the scene.
    y: usize,
}

impl Position {
    /// Creates a position from an `x` and a `y` coordinate.
    pub(crate) const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    /// Returns this position moved `offset` units along `axis`, or an error if
    /// the coordinate overflows `usize`.
    pub(crate) fn advance(self, axis: Axis, offset: usize) -> Result<Self, LayoutError> {
        match axis {
            Axis::Width => self
                .x
                .checked_add(offset)
                .map(|x| Self::new(x, self.y))
                .ok_or_else(|| LayoutError::ArithmeticOverflow("accumulating x position".into())),

            Axis::Height => self
                .y
                .checked_add(offset)
                .map(|y| Self::new(self.x, y))
                .ok_or_else(|| LayoutError::ArithmeticOverflow("accumulating y position".into())),
        }
    }

    /// Returns the distance from the left edge of the scene.
    pub(crate) const fn x(&self) -> usize {
        self.x
    }

    /// Returns the distance from the top edge of the scene.
    pub(crate) const fn y(&self) -> usize {
        self.y
    }
}
