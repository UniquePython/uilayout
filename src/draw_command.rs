use crate::color::Color;

pub(crate) enum DrawCommand {
    Rect {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        color: Color,
    },
}
