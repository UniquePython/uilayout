use crate::color::Color;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Style {
    background_color: Color,
}

impl Style {
    pub(crate) const fn new(background_color: Color) -> Self {
        Self { background_color }
    }

    pub(crate) const fn background_color(&self) -> Color {
        self.background_color
    }
}
