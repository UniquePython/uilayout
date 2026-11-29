//! The direction in which a container arranges its children.

use crate::axis::Axis;

/// The axis along which a [`Container`](crate::Container) lays out its children.
///
/// This is the container's *main axis*. Children are placed one after another
/// along it, in the order they were given. The other axis is the *cross axis*,
/// along which every child is sized independently of its siblings.
///
/// Coordinates start at the top-left corner of the scene: `x` grows rightward
/// and `y` grows downward.
///
/// # Examples
///
/// ```
/// use uilayout::{Container, Direction, Properties, Size, Style};
///
/// // Three boxes side by side, each 100 units wide.
/// let row = Container::new(
///     "row",
///     Style::default(),
///     Properties::new(Size::grow(), Direction::Horizontal),
///     [
///         Container::new("a", Style::default(), Properties::new(Size::new(100, uilayout::SizeKind::Grow), Direction::Vertical), []),
///         Container::new("b", Style::default(), Properties::new(Size::new(100, uilayout::SizeKind::Grow), Direction::Vertical), []),
///         Container::new("c", Style::default(), Properties::new(Size::new(100, uilayout::SizeKind::Grow), Direction::Vertical), []),
///     ],
/// );
/// ```
#[derive(Debug, Clone, Copy)]
pub enum Direction {
    /// Children are placed left to right.
    ///
    /// The main axis is the width and the cross axis is the height.
    Horizontal,

    /// Children are placed top to bottom.
    ///
    /// The main axis is the height and the cross axis is the width.
    Vertical,
}

impl Direction {
    /// Returns the axis along which children are placed.
    pub(crate) const fn main_axis(self) -> Axis {
        match self {
            Self::Horizontal => Axis::Width,
            Self::Vertical => Axis::Height,
        }
    }
}
