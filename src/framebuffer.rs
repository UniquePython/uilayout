use crate::color::Color;
use crate::draw_command::DrawCommand;

const BYTES_PER_PIXEL: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Framebuffer {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let len = width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(BYTES_PER_PIXEL))
            .expect("framebuffer dimensions overflow usize");

        Self {
            width,
            height,
            pixels: vec![0; len],
        }
    }

    pub const fn width(&self) -> usize {
        self.width
    }

    pub const fn height(&self) -> usize {
        self.height
    }

    pub const fn as_bytes(&self) -> &[u8] {
        self.pixels.as_slice()
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.pixels
    }

    pub fn clear(&mut self, color: Color) {
        let rgba = [color.r(), color.g(), color.b(), color.a()];
        for pixel in self.pixels.chunks_exact_mut(BYTES_PER_PIXEL) {
            pixel.copy_from_slice(&rgba);
        }
    }

    pub fn draw(&mut self, commands: &[DrawCommand]) {
        for command in commands {
            match command {
                DrawCommand::Rect {
                    x,
                    y,
                    width,
                    height,
                    color,
                } => self.fill_rect(*x, *y, *width, *height, *color),
            }
        }
    }

    fn fill_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: Color) {
        if color.a() == 0 {
            return;
        }

        // Clip to the buffer. Saturating, so absurd rects can't overflow.
        let x_end = x.saturating_add(width).min(self.width);
        let y_end = y.saturating_add(height).min(self.height);

        if x >= x_end || y >= y_end {
            return;
        }

        // Safe from overflow: `row * self.width + x_end <= self.width * self.height`,
        // and `new` already checked that product (times 4) fits in `usize`.
        for row in y..y_end {
            let start = (row * self.width + x) * BYTES_PER_PIXEL;
            let end = (row * self.width + x_end) * BYTES_PER_PIXEL;

            for pixel in self.pixels[start..end].chunks_exact_mut(BYTES_PER_PIXEL) {
                blend(pixel, color);
            }
        }
    }
}

const fn div255(x: u32) -> u32 {
    (x + 127) / 255
}

fn blend(dst: &mut [u8], src: Color) {
    let src_rgb = [src.r(), src.g(), src.b()];
    let src_a = u32::from(src.a());

    if src_a == 255 {
        dst.copy_from_slice(&[src_rgb[0], src_rgb[1], src_rgb[2], 255]);
        return;
    }

    // How much of the destination shows through the source.
    let dst_weight = div255(u32::from(dst[3]) * (255 - src_a));
    let out_a = src_a + dst_weight; // > 0, because the caller skips `src_a == 0`

    for i in 0..3 {
        let num = u32::from(src_rgb[i]) * src_a + u32::from(dst[i]) * dst_weight;
        // A weighted average of two u8 values, so it always fits in a u8.
        dst[i] = ((num + out_a / 2) / out_a) as u8;
    }
    dst[3] = out_a as u8;
}
