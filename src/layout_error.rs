//! The errors that layout can produce.

use std::{borrow::Cow, fmt};

use crate::axis::Axis;

/// The reason a [`Scene`](crate::Scene) couldn't be laid out.
///
/// Returned by [`Scene::commands`](crate::Scene::commands). Every error names
/// the container responsible, using the name you gave it in
/// [`Container::new`](crate::Container::new), so it can be found in your tree.
///
/// Layout is all-or-nothing: if any container doesn't fit, you get an error
/// and no draw commands at all.
///
/// # Matching
///
/// The enum and each of its variants are `#[non_exhaustive]`, so new errors
/// and new fields can be added without breaking your code. Always include a
/// wildcard arm when matching on the enum, and finish each variant pattern
/// with `..`.
///
/// The text produced by [`Display`](fmt::Display) is meant for people and its
/// exact wording may change between versions. Match on the variants if your
/// code needs to react to a specific error.
///
/// This type implements [`std::error::Error`], so it works with `?` in
/// functions returning `Box<dyn Error>` and with error-handling crates.
///
/// # Examples
///
/// ```
/// use uilayout::{Axis, Container, Direction, LayoutError, Properties, Scene, Size, SizeKind, Style};
///
/// let mut scene = Scene::new(100, 100);
///
/// // The root asks for 200 units of width in a 100-wide viewport.
/// scene.declare(Container::new(
///     "root",
///     Style::default(),
///     Properties::new(Size::new(200, SizeKind::Grow), Direction::Horizontal),
///     [],
/// ));
///
/// let err = scene.commands().unwrap_err();
///
/// match &err {
///     LayoutError::Overflow { name, axis, required, available, .. } => {
///         assert_eq!(name, "root");
///         assert_eq!(*axis, Axis::Width);
///         assert_eq!((*required, *available), (200, 100));
///     }
///     _ => panic!("unexpected error: {err}"),
/// }
///
/// // The message mentions the container by name.
/// assert!(err.to_string().contains("root"));
/// ```
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayoutError {
    /// A container asked for a constant size larger than the space available
    /// to it.
    ///
    /// This happens to the root when it is larger than the scene's viewport,
    /// and to a child whose constant size *across* its parent's main axis is
    /// larger than the parent. (A constant that is too large *along* the main
    /// axis is reported as [`LayoutError::ChildrenOverflow`] instead, because
    /// the parent's children no longer fit.)
    #[non_exhaustive]
    Overflow {
        /// The name of the container that asked for too much.
        name: Cow<'static, str>,

        /// The dimension that doesn't fit.
        axis: Axis,

        /// The size the container asked for.
        required: usize,

        /// The size that was available to it.
        available: usize,
    },

    /// The constant-sized children of a container add up to more than the
    /// container's size along its main axis.
    ///
    /// Children with [`SizeKind::Grow`](crate::SizeKind::Grow) are not counted
    /// here: they share whatever is left and can never cause this error.
    #[non_exhaustive]
    ChildrenOverflow {
        /// The name of the container whose children don't fit. This is the
        /// parent, not any of the children.
        name: Cow<'static, str>,

        /// The container's main axis: the dimension along which the children
        /// are placed.
        axis: Axis,

        /// The combined size of the container's constant-sized children.
        required: usize,

        /// The container's size along that axis.
        available: usize,
    },

    /// A size or position calculation overflowed `usize`.
    ///
    /// This takes absurdly large sizes to trigger, such as constant sizes
    /// close to `usize::MAX`. The text says which step of layout overflowed;
    /// it is meant for debugging, and its exact wording may change.
    #[non_exhaustive]
    ArithmeticOverflow(Cow<'static, str>),
}

/// Formats the error as a human-readable sentence.
///
/// The wording is not part of the stable API; match on the variants to react
/// to specific errors.
impl fmt::Display for LayoutError {
    /// Writes a one-line description of the error, naming the container that
    /// caused it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::Overflow {
                name,
                axis,
                required,
                available,
            } => {
                write!(
                    f,
                    "{name} requires {required} units of {axis}, but only {available} are available"
                )
            }
            LayoutError::ChildrenOverflow {
                name,
                axis,
                required,
                available,
            } => {
                write!(
                    f,
                    "{name}'s children require {required} units of {axis} combined, but only {available} are available"
                )
            }
            LayoutError::ArithmeticOverflow(context) => {
                write!(f, "arithmetic overflow while computing layout: {context}")
            }
        }
    }
}

/// Lets `LayoutError` be used as a standard error.
///
/// It never has an underlying cause, so [`source`](std::error::Error::source)
/// always returns `None`.
impl std::error::Error for LayoutError {}
