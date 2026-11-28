use crate::color::Color;

#[derive(Debug, Clone, Copy, Default)]
pub struct Style {
    background_color: Color,
}

impl Style {
    #[must_use]
    pub const fn new(background_color: Color) -> Self {
        Self { background_color }
    }

    pub(crate) const fn background_color(&self) -> Color {
        self.background_color
    }
}
