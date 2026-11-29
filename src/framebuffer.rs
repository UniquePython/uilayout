//! A CPU pixel buffer and a software renderer for draw commands.

use crate::color::Color;
use crate::draw_command::DrawCommand;

/// The number of bytes each pixel takes: one each for red, green, blue and
/// alpha.
const BYTES_PER_PIXEL: usize = 4;

/// A buffer of pixels that [`DrawCommand`]s can be rendered into.
///
/// This is a ready-made CPU renderer for the output of
/// [`Scene::commands`](crate::Scene::commands). If you would rather draw with
/// a GPU, a terminal, or anything else, skip it and consume the commands
/// yourself.
///
/// # Pixel format
///
/// The bytes you get from [`as_bytes`](Framebuffer::as_bytes) and
/// [`into_bytes`](Framebuffer::into_bytes) are always laid out as follows, so
/// you can rely on it:
///
/// - **RGBA, 8 bits per channel**, in the order red, green, blue, alpha.
/// - **Straight (non-premultiplied) alpha.**
/// - **Row-major, starting at the top-left corner.** Row 0 is the top row and
///   pixels run left to right within a row.
/// - **Tightly packed**, with no padding between rows. A row is `width * 4`
///   bytes, and the pixel at `(x, y)` starts at byte `(y * width + x) * 4`.
///
/// This matches what most image and GPU-texture APIs expect for 8-bit RGBA
/// data. If your consumer wants a different channel order or premultiplied
/// alpha, convert the bytes yourself.
///
/// A new buffer is fully transparent (every byte is zero).
///
/// # Size
///
/// A framebuffer does not have to match your scene's viewport. Drawing
/// commands that fall partly or fully outside the buffer are clipped, never an
/// error.
///
/// All of the memory, `width * height * 4` bytes, is allocated up front.
///
/// # Debug output
///
/// The `Debug` implementation prints every byte of the buffer, which is
/// rarely what you want for anything larger than a tiny image.
///
/// # Examples
///
/// ```
/// use uilayout::{Color, Container, Direction, Framebuffer, Properties, Scene, Size, Style};
///
/// let mut scene = Scene::new(4, 2);
/// scene.declare(Container::new(
///     "root",
///     Style::new(Color::RED),
///     Properties::new(Size::grow(), Direction::Horizontal),
///     [],
/// ));
///
/// let mut framebuffer = Framebuffer::new(4, 2);
/// framebuffer.clear(Color::WHITE);
/// framebuffer.draw(&scene.commands().unwrap());
///
/// let bytes = framebuffer.as_bytes();
/// assert_eq!(bytes.len(), 4 * 2 * 4);
/// assert_eq!(&bytes[..4], &[255, 0, 0, 255]); // the top-left pixel is red
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Framebuffer {
    /// The width of the buffer in pixels.
    width: usize,

    /// The height of the buffer in pixels.
    height: usize,

    /// The pixel data: `width * height * 4` bytes of RGBA, row by row.
    pixels: Vec<u8>,
}

impl Framebuffer {
    /// Creates a fully transparent buffer of `width` by `height` pixels.
    ///
    /// A width or height of zero is allowed and gives an empty buffer.
    ///
    /// # Panics
    ///
    /// Panics if `width * height * 4` overflows `usize`. (A buffer anywhere
    /// near that size would not fit in memory anyway.)
    ///
    /// # Examples
    ///
    /// ```
    /// use uilayout::Framebuffer;
    ///
    /// let framebuffer = Framebuffer::new(3, 2);
    /// assert_eq!((framebuffer.width(), framebuffer.height()), (3, 2));
    /// assert_eq!(framebuffer.as_bytes().len(), 3 * 2 * 4);
    /// assert!(framebuffer.as_bytes().iter().all(|&byte| byte == 0));
    /// ```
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

    /// Returns the width of the buffer in pixels.
    pub const fn width(&self) -> usize {
        self.width
    }

    /// Returns the height of the buffer in pixels.
    pub const fn height(&self) -> usize {
        self.height
    }

    /// Returns the pixel data as RGBA bytes, row by row from the top-left.
    ///
    /// See [the type's documentation](Framebuffer#pixel-format) for the exact
    /// layout. The slice is always `width * height * 4` bytes long.
    pub const fn as_bytes(&self) -> &[u8] {
        self.pixels.as_slice()
    }

    /// Consumes the framebuffer and returns the pixel data, in the same layout
    /// as [`as_bytes`](Framebuffer::as_bytes).
    ///
    /// Use this when you want to own the bytes without copying them.
    pub fn into_bytes(self) -> Vec<u8> {
        self.pixels
    }

    /// Sets every pixel to `color`.
    ///
    /// The color replaces what was there; it is *not* blended, even if it is
    /// transparent. `clear(Color::TRANSPARENT)` therefore resets the buffer to
    /// its initial state, and clearing to an opaque color gives later drawing
    /// a solid background to blend over.
    pub fn clear(&mut self, color: Color) {
        let rgba = [color.r(), color.g(), color.b(), color.a()];
        for pixel in self.pixels.chunks_exact_mut(BYTES_PER_PIXEL) {
            pixel.copy_from_slice(&rgba);
        }
    }

    /// Draws `commands` into the buffer, in order.
    ///
    /// Later commands paint over earlier ones, which is exactly the order
    /// [`Scene::commands`](crate::Scene::commands) produces them in. Calling
    /// `draw` several times keeps painting on top of what is already there.
    ///
    /// - **Blending:** each rectangle is blended over the existing pixels
    ///   using its color's alpha ("source over", with straight alpha). A fully
    ///   opaque color replaces the pixels underneath it, and a fully
    ///   transparent one changes nothing. Results are rounded to whole
    ///   numbers, so repeated blending of semi-transparent colors can differ
    ///   from the ideal result by a small amount.
    /// - **Clipping:** the parts of a rectangle outside the buffer are
    ///   ignored. A rectangle entirely outside the buffer does nothing.
    ///
    /// # Examples
    ///
    /// Blending a half-transparent black over opaque white gives mid-grey:
    ///
    /// ```
    /// use uilayout::{Color, Container, Direction, Framebuffer, Properties, Scene, Size, Style};
    ///
    /// let mut scene = Scene::new(1, 1);
    /// scene.declare(Container::new(
    ///     "shade",
    ///     Style::new(Color::new(0, 0, 0, 128)),
    ///     Properties::new(Size::grow(), Direction::Horizontal),
    ///     [],
    /// ));
    ///
    /// let mut framebuffer = Framebuffer::new(1, 1);
    /// framebuffer.clear(Color::WHITE);
    /// framebuffer.draw(&scene.commands().unwrap());
    ///
    /// assert_eq!(framebuffer.as_bytes(), &[127, 127, 127, 255]);
    /// ```
    ///
    /// A buffer smaller than the scene simply shows the part that fits:
    ///
    /// ```
    /// use uilayout::{Color, Container, Direction, Framebuffer, Properties, Scene, Size, Style};
    ///
    /// let mut scene = Scene::new(4, 4);
    /// scene.declare(Container::new(
    ///     "root",
    ///     Style::new(Color::RED),
    ///     Properties::new(Size::grow(), Direction::Horizontal),
    ///     [],
    /// ));
    ///
    /// let mut framebuffer = Framebuffer::new(2, 2);
    /// framebuffer.draw(&scene.commands().unwrap());
    ///
    /// assert_eq!(framebuffer.as_bytes(), [255, 0, 0, 255].repeat(4).as_slice());
    /// ```
    pub fn draw(&mut self, commands: &[DrawCommand]) {
        for command in commands {
            match command {
                DrawCommand::Rect {
                    x,
                    y,
                    width,
                    height,
                    color,
                    ..
                } => self.fill_rect(*x, *y, *width, *height, *color),
            }
        }
    }

    /// Blends a solid rectangle over the buffer, clipped to the buffer's
    /// bounds.
    ///
    /// Does nothing if `color` is fully transparent or if no part of the
    /// rectangle is inside the buffer. The rectangle extends right from `x`
    /// and down from `y`; any of the four values may be far larger than the
    /// buffer, and none of the arithmetic can overflow.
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

/// Divides `x` by 255, rounding to the nearest whole number.
///
/// Meant for products of two 8-bit values, so `x` is at most `255 * 255`.
/// Within that range the addition cannot overflow.
const fn div255(x: u32) -> u32 {
    (x + 127) / 255
}

/// Blends the color `src` over the pixel `dst`, in place.
///
/// This is the standard "source over" operation with straight alpha, done in
/// integer math. In terms of weights:
///
/// - the source contributes with weight `src.a`;
/// - the destination contributes with weight `dst.a * (255 - src.a) / 255`;
/// - the new alpha is the sum of the two weights, and each new color channel is
///   the average of the source's and destination's channel values, weighted
///   the same way.
///
/// A fully opaque source (`src.a == 255`) skips the math and simply replaces
/// the pixel. Every division is rounded to the nearest whole number.
///
/// `dst` must be exactly one pixel: four bytes, in RGBA order. The caller must
/// not pass a fully transparent source over a fully transparent destination,
/// since the resulting alpha would be zero and the channel averages would
/// divide by it; [`Framebuffer::fill_rect`] avoids this by skipping every
/// fully transparent color before blending.
///
/// # Panics
///
/// Panics (division by zero) if `src` and `dst` are both fully transparent, as
/// described above.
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
