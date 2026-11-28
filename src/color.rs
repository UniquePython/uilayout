//! RGBA colors.

/// An RGBA color: red, green, blue and alpha, each from 0 to 255.
///
/// Alpha is **straight** (non-premultiplied): the red, green and blue channels
/// describe the color itself, independent of how transparent it is. An alpha of
/// `0` is fully transparent and `255` is fully opaque. When drawn, a color is
/// blended over whatever is underneath it according to its alpha.
///
/// [`Color::default()`] is fully transparent black, `(0, 0, 0, 0)`, the same as
/// [`Color::TRANSPARENT`].
///
/// Comparison (`==`) checks all four channels, so two fully transparent colors
/// with different red, green or blue values are *not* equal, even though they
/// look identical when drawn.
///
/// # Examples
///
/// ```
/// use uilayout::Color;
///
/// // Opaque dark grey.
/// let grey = Color::opaque(30, 30, 30);
///
/// // Half-transparent red.
/// let tint = Color::new(255, 0, 0, 128);
///
/// // A named constant.
/// let background = Color::WHITE;
///
/// assert_eq!(grey.a(), 255);
/// assert_eq!(tint.r(), 255);
/// assert_eq!(Color::default(), Color::TRANSPARENT);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Color {
    /// The red channel, from 0 (none) to 255 (full).
    r: u8,

    /// The green channel, from 0 (none) to 255 (full).
    g: u8,

    /// The blue channel, from 0 (none) to 255 (full).
    b: u8,

    /// The alpha channel, from 0 (fully transparent) to 255 (fully opaque).
    a: u8,
}

impl Color {
    /// Fully transparent black, `(0, 0, 0, 0)`. This is also the default.
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);

    /// Opaque black, `(0, 0, 0, 255)`.
    pub const BLACK: Self = Self::opaque(0, 0, 0);

    /// Opaque white, `(255, 255, 255, 255)`.
    pub const WHITE: Self = Self::opaque(255, 255, 255);

    /// Opaque pure red, `(255, 0, 0, 255)`.
    pub const RED: Self = Self::opaque(255, 0, 0);

    /// Opaque pure green, `(0, 255, 0, 255)`.
    pub const GREEN: Self = Self::opaque(0, 255, 0);

    /// Opaque pure blue, `(0, 0, 255, 255)`.
    pub const BLUE: Self = Self::opaque(0, 0, 255);
}

impl Color {
    /// Creates a color from red, green, blue and alpha channels.
    ///
    /// Alpha is straight: `0` is fully transparent and `255` is fully opaque.
    /// For an opaque color, use [`Color::opaque`].
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Creates a fully opaque color from red, green and blue channels.
    ///
    /// Shorthand for [`Color::new`] with an alpha of `255`.
    #[must_use]
    pub const fn opaque(r: u8, g: u8, b: u8) -> Self {
        Self::new(r, g, b, 255)
    }

    /// Returns the red channel, from 0 to 255.
    #[must_use]
    pub const fn r(&self) -> u8 {
        self.r
    }

    /// Returns the green channel, from 0 to 255.
    #[must_use]
    pub const fn g(&self) -> u8 {
        self.g
    }

    /// Returns the blue channel, from 0 to 255.
    #[must_use]
    pub const fn b(&self) -> u8 {
        self.b
    }

    /// Returns the alpha channel: `0` is fully transparent, `255` is fully
    /// opaque.
    #[must_use]
    pub const fn a(&self) -> u8 {
        self.a
    }
}
