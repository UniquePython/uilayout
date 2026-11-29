//! A concrete width and height, after layout has resolved them.

use crate::axis::Axis;

/// A concrete width and height in layout units.
///
/// [`Size`](crate::Size) describes what a container *asks for* (a constant or
/// "grow"). `ComputedSize` is what is *left* once those requests have been
/// resolved against the available space, so both dimensions are plain numbers.
///
/// It is also used for the scene's viewport and for the space a parent offers
/// to a child while layout is running.
///
/// Units are unspecified: pixels, terminal cells, or whatever your renderer
/// uses.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ComputedSize {
    /// The horizontal extent.
    width: usize,

    /// The vertical extent.
    height: usize,
}

impl ComputedSize {
    /// Creates a size from a width and a height.
    pub(crate) const fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    /// Builds a size from a main-axis length and a cross-axis length.
    pub(crate) const fn from_axes(main_axis: Axis, main: usize, cross: usize) -> Self {
        match main_axis {
            Axis::Width => Self::new(main, cross),
            Axis::Height => Self::new(cross, main),
        }
    }

    /// Returns the length along `axis`.
    pub(crate) const fn along(&self, axis: Axis) -> usize {
        match axis {
            Axis::Width => self.width,
            Axis::Height => self.height,
        }
    }

    /// Returns the horizontal extent.
    pub(crate) const fn width(&self) -> usize {
        self.width
    }

    /// Returns the vertical extent.
    pub(crate) const fn height(&self) -> usize {
        self.height
    }
}
