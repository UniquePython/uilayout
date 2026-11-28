//! Visual styling for containers.

use crate::color::Color;

/// How a [`Container`](crate::Container) looks.
///
/// Right now a style holds only a background color. It is kept as its own type
/// so that more visual properties can be added without changing how containers
/// are built.
///
/// [`Style::default()`] has a fully transparent background, so a container
/// with the default style draws nothing visible. That is handy for containers
/// that exist only to group and position their children.
///
/// # Examples
///
/// ```
/// use uilayout::{Color, Style};
///
/// // An opaque dark-grey background.
/// let panel = Style::new(Color::opaque(30, 30, 30));
///
/// // No visible background at all.
/// let invisible = Style::default();
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Style {
    /// The color this container's rectangle is filled with.
    background_color: Color,
}

impl Style {
    /// Creates a style with the given background color.
    ///
    /// The color's alpha is respected: a semi-transparent background lets
    /// whatever was drawn underneath show through.
    #[must_use]
    pub const fn new(background_color: Color) -> Self {
        Self { background_color }
    }

    /// Returns the background color.
    ///
    /// Used internally to produce the fill color of a container's
    /// [`DrawCommand::Rect`](crate::DrawCommand::Rect).
    pub(crate) const fn background_color(&self) -> Color {
        self.background_color
    }
}
