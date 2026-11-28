use crate::color::Color;

#[derive(Debug, Default)]
pub(crate) struct Style {
    background_color: Color,
}

impl Style {
    pub(crate) fn new(background_color: Color) -> Self {
        Self { background_color }
    }
}
