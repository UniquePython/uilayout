//! A small layout engine that turns a tree of containers into draw commands.
//!
//! You describe a user interface as nested [`Container`]s. Each one says how
//! big it wants to be (a fixed size, or "as much as possible"), which way it
//! stacks its children, and what color it is. This crate works out where every
//! container ends up and gives you a flat list of [`DrawCommand`]s to render
//! with whatever you like. It has no dependencies and contains no `unsafe`
//! code.
//!
//! The pieces fit together like this:
//!
//! 1. Build a tree of [`Container`]s.
//! 2. Put it in a [`Scene`] that has the size of your drawing area, and ask
//!    the scene for its [`DrawCommand`]s.
//! 3. Draw the commands yourself, or hand them to a [`Framebuffer`] to get
//!    RGBA pixels.
//!
//! # Quick start
//!
//! ```
//! # fn main() -> Result<(), uilayout::LayoutError> {
//! use uilayout::prelude::*;
//!
//! // The area we are drawing into: 320 wide, 200 tall.
//! let mut scene = Scene::new(320, 200);
//!
//! // A white page with a blue 32-unit-tall header; the body fills the rest.
//! scene.declare(Container::new(
//!     "page",
//!     Style::new(Color::WHITE),
//!     Properties::new(Size::grow(), Direction::Vertical),
//!     [
//!         Container::new(
//!             "header",
//!             Style::new(Color::BLUE),
//!             Properties::new(Size::new(SizeKind::Grow, 32), Direction::Horizontal),
//!             [],
//!         ),
//!         Container::new(
//!             "body",
//!             Style::default(),
//!             Properties::new(Size::grow(), Direction::Horizontal),
//!             [],
//!         ),
//!     ],
//! ));
//!
//! // Lay the tree out. This fails if something doesn't fit.
//! let commands = scene.commands()?;
//!
//! // Render the commands into RGBA pixels.
//! let mut framebuffer = Framebuffer::new(320, 200);
//! framebuffer.draw(&commands);
//!
//! let rgba: Vec<u8> = framebuffer.into_bytes();
//! assert_eq!(rgba.len(), 320 * 200 * 4);
//! # Ok(())
//! # }
//! ```
//!
//! # How layout works
//!
//! Every container has a [`Direction`], which is the axis (its *main axis*)
//! along which its children are placed, one after another with no gaps. On
//! that axis, children with a constant size take what they asked for, and the
//! children that [`Grow`](SizeKind::Grow) share the space that is left, with
//! the last one getting any remainder. On the other axis, each child is sized
//! independently: a constant takes its size, and a `Grow` fills the container.
//! The root is laid out inside the [`Scene`]'s viewport the same way.
//!
//! If a constant size doesn't fit, layout fails with a [`LayoutError`] that
//! names the offending container, and no commands are produced. See
//! [`Container`] for the full rules.
//!
//! # Draw order and coordinates
//!
//! [`DrawCommand`]s are in painting order: a parent comes before its children,
//! and siblings come in the order they were declared, so executing the
//! commands from first to last, with later ones painting over earlier ones,
//! gives the right picture.
//!
//! Coordinates are unsigned and unitless (pixels, terminal cells, anything
//! you like). The origin is the top-left corner of the scene, `x` grows
//! rightward and `y` grows downward.
//!
//! # Colors
//!
//! A [`Color`] is RGBA with 8 bits per channel and straight
//! (non-premultiplied) alpha. [`Container`]s with the default [`Style`] are
//! fully transparent, so they take up space without drawing anything.
//!
//! # Where to start
//!
//! - [`Scene`]: the entry point.
//! - [`Container`]: the tree you build, and the full layout rules.
//! - [`DrawCommand`]: what layout produces.
//! - [`Framebuffer`]: a ready-made CPU renderer.
//! - [`LayoutError`]: what can go wrong.

#![deny(missing_debug_implementations)]

mod axis;
mod color;
mod compute;
mod computed_size;
mod container;
mod direction;
mod draw;
mod draw_command;
mod framebuffer;
mod layout;
mod layout_error;
mod position;
mod properties;
mod scene;
mod size;
mod sizekind;
mod style;

pub use axis::Axis;
pub use color::Color;
pub use container::Container;
pub use direction::Direction;
pub use draw_command::DrawCommand;
pub use framebuffer::Framebuffer;
pub use layout_error::LayoutError;
pub use properties::Properties;
pub use scene::Scene;
pub use size::Size;
pub use sizekind::SizeKind;
pub use style::Style;

/// Everything most programs need, in a single import.
///
/// `use uilayout::prelude::*;` brings every public type of the crate into
/// scope. It contains exactly what is available from the crate root, so it is
/// purely a convenience: `uilayout::Scene` and `uilayout::prelude::Scene` are
/// the same type.
pub mod prelude {
    pub use crate::{
        Axis, Color, Container, Direction, DrawCommand, Framebuffer, LayoutError, Properties,
        Scene, Size, SizeKind, Style,
    };
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
