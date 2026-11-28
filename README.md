# uilayout

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE-MIT)
[![MSRV: 1.87](https://img.shields.io/badge/rustc-1.87+-orange.svg)](https://www.rust-lang.org)
[![Crates.io](https://img.shields.io/crates/v/uilayout.svg)](https://crates.io/crates/uilayout)
[![Docs.rs](https://img.shields.io/docsrs/uilayout)](https://docs.rs/uilayout)

A small layout engine that turns a tree of containers into draw commands.

![A page with a header, a sidebar and three cards, rendered by uilayout](https://raw.githubusercontent.com/UniquePython/uilayout/main/assets/showcase.png)

You describe an interface as nested containers. Each one says how big it wants to be (a fixed size, or "as much as possible"), which way it stacks its children, and what color it is. `uilayout` works out where everything ends up and gives you a flat list of rectangles to draw.

- **No dependencies**, and no `unsafe` code (it is forbidden by a lint).
- **Renderer-agnostic output.** Draw the commands with a GPU, a terminal, SVG, or anything else.
- **A built-in CPU renderer** if you just want RGBA pixels.

## Installation

```sh
cargo add uilayout
```

Requires Rust 1.87 or newer.

## Quick start

```rust
use uilayout::prelude::*;

// The area we are drawing into.
let mut scene = Scene::new(640, 400);

// A page: a 48-unit header on top, and below it a body made of a 160-wide
// sidebar and a content area split into three equal cards.
scene.declare(Container::new(
    "page",
    Style::new(Color::opaque(24, 24, 32)),
    Size::grow(),
    Direction::Vertical,
    [
        Container::new(
            "header",
            Style::new(Color::opaque(40, 44, 60)),
            Size::new(SizeKind::Grow, 48),
            Direction::Horizontal,
            [],
        ),
        Container::new(
            "body",
            Style::default(),
            Size::grow(),
            Direction::Horizontal,
            [
                Container::new(
                    "sidebar",
                    Style::new(Color::opaque(52, 58, 80)),
                    Size::new(160, SizeKind::Grow),
                    Direction::Vertical,
                    [],
                ),
                Container::new(
                    "content",
                    Style::default(),
                    Size::grow(),
                    Direction::Horizontal,
                    [
                        Container::new(
                            "card-1",
                            Style::new(Color::opaque(235, 100, 100)),
                            Size::grow(),
                            Direction::Vertical,
                            [],
                        ),
                        Container::new(
                            "card-2",
                            Style::new(Color::opaque(240, 180, 70)),
                            Size::grow(),
                            Direction::Vertical,
                            [],
                        ),
                        Container::new(
                            "card-3",
                            Style::new(Color::opaque(70, 190, 170)),
                            Size::grow(),
                            Direction::Vertical,
                            [],
                        ),
                    ],
                ),
            ],
        ),
    ],
));

// Lay the tree out. This fails if something doesn't fit.
let commands = scene.commands().unwrap();

// Render the commands into RGBA pixels.
let mut framebuffer = Framebuffer::new(640, 400);
framebuffer.draw(&commands);

// 640 * 400 * 4 bytes, ready for your image or GPU API.
let rgba: Vec<u8> = framebuffer.into_bytes();
```

## How layout works

Every container has a direction, which is the axis its children are placed along, one after another with no gaps. This is its *main axis*.

- **Along the main axis**, children with a constant size take what they asked for. The children that grow share the space that is left, and the last one gets any remainder, so the children always fill the container exactly.
- **Across it**, each child is sized on its own: a constant takes its size, and a growing child fills the container.
- The root is laid out inside the scene's viewport in the same way, so it may grow to fill it.

If a constant size doesn't fit, `Scene::commands` returns a `LayoutError` that names the offending container, and no commands are produced.

## Using the output

`Scene::commands` returns `DrawCommand`s in painting order: a parent comes before its children, and siblings come in the order they were declared. Execute them from first to last, with later commands painting over earlier ones, and you have the picture.

Coordinates are unsigned and unitless (pixels, terminal cells, whatever you like). The origin is the top-left corner, `x` grows rightward and `y` grows downward. Colors are RGBA with 8 bits per channel and straight (non-premultiplied) alpha.

The `Framebuffer` renderer produces tightly packed RGBA bytes, row by row from the top-left, which is what most image and texture APIs expect for 8-bit RGBA.

## License

Licensed under the [MIT license](LICENSE-MIT).
