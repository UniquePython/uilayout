use crate::color::Color;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DrawCommand {
    #[non_exhaustive]
    Rect {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        color: Color,
    },
}
