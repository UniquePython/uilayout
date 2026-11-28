//! A point in the scene's coordinate system.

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

    /// Returns the distance from the left edge of the scene.
    pub(crate) const fn x(&self) -> usize {
        self.x
    }

    /// Returns the distance from the top edge of the scene.
    pub(crate) const fn y(&self) -> usize {
        self.y
    }
}
