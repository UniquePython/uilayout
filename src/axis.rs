//! The two axes of a layout.

use std::fmt;

/// One of the two axes of the layout: horizontal (width) or vertical (height).
///
/// This crate reports an `Axis` in [`LayoutError`](crate::LayoutError) to say
/// which dimension ran out of space. It is not used to build layouts: for
/// that, see [`Direction`](crate::Direction).
///
/// Its [`Display`](fmt::Display) form is lowercase, `"width"` or `"height"`,
/// so it reads naturally inside error messages.
///
/// # Examples
///
/// ```
/// use uilayout::Axis;
///
/// assert_eq!(Axis::Width.to_string(), "width");
/// assert_eq!(Axis::Height.to_string(), "height");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// The horizontal axis, measured as a width.
    Width,

    /// The vertical axis, measured as a height.
    Height,
}

impl Axis {
    /// Returns the other axis.
    pub(crate) const fn cross(self) -> Self {
        match self {
            Self::Width => Self::Height,
            Self::Height => Self::Width,
        }
    }
}

/// Formats the axis as the lowercase word `"width"` or `"height"`.
impl fmt::Display for Axis {
    /// Writes `"width"` for [`Axis::Width`] and `"height"` for [`Axis::Height`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Axis::Width => write!(f, "width"),
            Axis::Height => write!(f, "height"),
        }
    }
}
