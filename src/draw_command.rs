use crate::color::Color;

pub enum DrawCommand {
    Rect {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        color: Color,
    },
}
