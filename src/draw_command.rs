//! The drawing instructions that layout produces.

use crate::color::Color;

/// A single drawing instruction, in the scene's coordinate system.
///
/// You get these from [`Scene::commands`](crate::Scene::commands). The order of
/// the commands matters: they are meant to be executed from first to last, so
/// later commands paint over earlier ones. A parent is always drawn before its
/// children, and children are drawn in the order they were given.
///
/// You can render them yourself (to a GPU, a terminal, an SVG file, ...) or
/// hand them to a [`Framebuffer`](crate::Framebuffer) for a ready-made CPU
/// renderer.
///
/// Coordinates are unitless and start at the top-left corner of the scene: `x`
/// grows rightward and `y` grows downward.
///
/// # Construction and matching
///
/// Commands can only be created by this crate. Each variant is marked
/// `#[non_exhaustive]`, which also lets new fields be added to a variant
/// without breaking your code. When you match on a variant, finish the pattern
/// with `..` to allow for that.
///
/// The enum itself is *not* `#[non_exhaustive]`, so you can match on it
/// exhaustively and the compiler will tell you when a new kind of command is
/// added. Since this crate is pre-1.0, that can happen in a minor release.
///
/// # Examples
///
/// ```
/// use uilayout::{Color, Container, Direction, DrawCommand, Properties, Scene, Size, Style};
///
/// let mut scene = Scene::new(100, 50);
/// scene.declare(Container::new(
///     "root",
///     Style::new(Color::WHITE),
///     Properties::new(Size::grow(), Direction::Horizontal),
///     [],
/// ));
///
/// let commands = scene.commands().unwrap();
/// assert_eq!(commands.len(), 1);
///
/// match &commands[0] {
///     DrawCommand::Rect { x, y, width, height, color, .. } => {
///         assert_eq!((*x, *y, *width, *height), (0, 0, 100, 50));
///         assert_eq!(*color, Color::WHITE);
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawCommand {
    /// Fill an axis-aligned rectangle with a solid color.
    ///
    /// The color is blended over whatever was drawn before it, using its alpha
    /// (see [`Color`]). A fully transparent color draws nothing visible, which
    /// is what a container with the default [`Style`](crate::Style) produces.
    #[non_exhaustive]
    Rect {
        /// Horizontal position of the rectangle's left edge.
        x: usize,

        /// Vertical position of the rectangle's top edge.
        y: usize,

        /// Width of the rectangle, extending rightward from `x`.
        width: usize,

        /// Height of the rectangle, extending downward from `y`.
        height: usize,

        /// The fill color, with straight (non-premultiplied) alpha.
        color: Color,
    },
}
