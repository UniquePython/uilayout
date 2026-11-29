//! The size a container asks for.

use crate::axis::Axis;
use crate::sizekind::SizeKind;

/// The size a [`Container`](crate::Container) *asks for*: a [`SizeKind`] for
/// its width and another for its height.
///
/// This is a request, not a result. Each dimension can be a fixed number of
/// units or [`SizeKind::Grow`], and the actual numbers are only worked out
/// during layout, once the available space is known. See [`SizeKind`] for how
/// each kind is resolved.
///
/// Units are unspecified: pixels, terminal cells, or whatever your renderer
/// uses.
///
/// # Examples
///
/// ```
/// use uilayout::{Size, SizeKind};
///
/// // Exactly 200 wide, as tall as the available space allows.
/// let sidebar = Size::new(200, SizeKind::Grow);
///
/// // Exactly 200 by 100.
/// let fixed = Size::new(200, 100);
///
/// // Fills all the available space in both dimensions.
/// let fill = Size::grow();
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Size {
    /// What the container asks for horizontally.
    width: SizeKind,

    /// What the container asks for vertically.
    height: SizeKind,
}

impl Size {
    /// Creates a size from a width and a height.
    ///
    /// Each argument can be a [`SizeKind`] or a plain `usize`, which becomes
    /// [`SizeKind::Constant`].
    #[must_use]
    pub fn new(width: impl Into<SizeKind>, height: impl Into<SizeKind>) -> Self {
        Self {
            width: width.into(),
            height: height.into(),
        }
    }

    /// Creates a size that grows in both dimensions.
    ///
    /// This is shorthand for `Size::new(SizeKind::Grow, SizeKind::Grow)`.
    #[must_use]
    pub fn grow() -> Self {
        Self::new(SizeKind::Grow, SizeKind::Grow)
    }

    /// Returns what the container asks for along `axis`.
    pub(crate) const fn along(&self, axis: Axis) -> SizeKind {
        match axis {
            Axis::Width => self.width,
            Axis::Height => self.height,
        }
    }

    /// Returns what the container asks for horizontally.
    pub(crate) const fn width(&self) -> SizeKind {
        self.width
    }

    /// Returns what the container asks for vertically.
    pub(crate) const fn height(&self) -> SizeKind {
        self.height
    }
}
