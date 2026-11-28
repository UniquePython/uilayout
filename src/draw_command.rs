use crate::color::Color;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawCommand {
    Rect {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        color: Color,
    },
}
