//! How much space a container asks for along one axis.

/// How much space a container asks for along a single axis.
///
/// Every [`Size`](crate::Size) has one `SizeKind` for its width and one for its
/// height. Sizes are unitless: they can be pixels, terminal cells, or anything
/// else your renderer understands.
///
/// More kinds may be added in future versions, so this enum is
/// `#[non_exhaustive]`. A plain number converts into [`SizeKind::Constant`]
/// via [`From<usize>`](#impl-From%3Cusize%3E-for-SizeKind), so
/// `Size::new(200, SizeKind::Grow)` works.
///
/// # How each kind is resolved
///
/// Along a parent's **main axis** (see [`Direction`](crate::Direction)):
///
/// 1. All [`Constant`](SizeKind::Constant) children take their requested size.
/// 2. The space left over is divided evenly among the [`Grow`](SizeKind::Grow)
///    children. If it doesn't divide evenly, the **last** `Grow` child gets the
///    remainder, so the children always fill the parent exactly, with no gaps.
///
/// Along the **cross axis**, each child is resolved independently against the
/// parent's size: `Constant` takes its requested size and `Grow` fills the
/// whole parent.
///
/// The root container is treated the same way, with the scene's viewport
/// playing the role of the parent.
///
/// If a `Constant` asks for more space than is available, layout fails with
/// [`LayoutError::Overflow`](crate::LayoutError::Overflow). If the
/// `Constant` children along the main axis add up to more than the parent
/// offers, it fails with
/// [`LayoutError::ChildrenOverflow`](crate::LayoutError::ChildrenOverflow).
///
/// # Examples
///
/// ```
/// use uilayout::SizeKind;
///
/// // A plain number converts into `Constant`.
/// assert!(matches!(SizeKind::from(200), SizeKind::Constant(200)));
/// ```
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum SizeKind {
    /// Exactly this many units, no more and no less.
    Constant(usize),

    /// As much space as is available.
    ///
    /// Along the main axis, the space left over after all `Constant` siblings
    /// is shared evenly among the `Grow` siblings. Along the cross axis, this
    /// fills the entire parent.
    Grow,
}

/// Converts a plain number of units into [`SizeKind::Constant`].
impl From<usize> for SizeKind {
    /// Returns [`SizeKind::Constant`] holding `value`.
    fn from(value: usize) -> Self {
        Self::Constant(value)
    }
}
