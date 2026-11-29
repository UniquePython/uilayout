//! The building block of a layout: a rectangle that can contain other
//! rectangles.

use std::borrow::Cow;

use crate::properties::Properties;
use crate::style::Style;

/// A rectangle that may contain child containers: one node of the tree you
/// declare and hand to a [`Scene`](crate::Scene).
///
/// A container is only a *description*. Nothing is measured or placed when you
/// create one; positions and sizes are worked out when
/// [`Scene::commands`](crate::Scene::commands) is called.
///
/// # How children are laid out
///
/// A container's [`Direction`](crate::Direction), set through its
/// [`Properties`](crate::Properties), picks its **main axis**. Its children
/// are placed one after another along that axis, in the order they were given.
///
/// - **Main axis:** every child with a [`Constant`](crate::SizeKind::Constant)
///   size takes what it asked for. The space left over is split evenly among
///   the [`Grow`](crate::SizeKind::Grow) children, and the **last** `Grow`
///   child gets any remainder. The children therefore always add up to exactly
///   the container's size along that axis.
/// - **Cross axis:** each child is sized independently. A `Constant` child
///   takes what it asked for and a `Grow` child fills the container.
///
/// Because a child can never be larger than its parent (layout fails instead,
/// see below), children always lie entirely inside their parent. If the
/// children don't fill the container, which only happens when no child grows,
/// the remaining space is left empty at the end of the main axis.
///
/// Each container is drawn as a filled rectangle using its [`Style`], and a
/// parent is drawn before its children. See
/// [`DrawCommand`](crate::DrawCommand).
///
/// # Errors during layout
///
/// Creating a container never fails. Problems show up in
/// [`Scene::commands`](crate::Scene::commands), which returns a
/// [`LayoutError`](crate::LayoutError) if a `Constant` size doesn't fit in the
/// space available to it, or if the `Constant` children of a container add up
/// to more than the container's size along its main axis. The container's name
/// is included in the error message.
///
/// # Examples
///
/// A page with a header, and a body split into a sidebar and a content area:
///
/// ```
/// use uilayout::{Color, Container, Direction, DrawCommand, Properties, Scene, Size, SizeKind, Style};
///
/// let page = Container::new(
///     "page",
///     Style::default(),
///     Properties::new(Size::grow(), Direction::Vertical),
///     [
///         Container::new(
///             "header",
///             Style::new(Color::BLUE),
///             Properties::new(Size::new(SizeKind::Grow, 40), Direction::Horizontal),
///             [],
///         ),
///         Container::new(
///             "body",
///             Style::default(),
///             Properties::new(Size::grow(), Direction::Horizontal),
///             [
///                 Container::new(
///                     "sidebar",
///                     Style::new(Color::BLACK),
///                     Properties::new(Size::new(200, SizeKind::Grow), Direction::Vertical),
///                     [],
///                 ),
///                 Container::new(
///                     "content",
///                     Style::new(Color::WHITE),
///                     Properties::new(Size::grow(), Direction::Vertical),
///                     [],
///                 ),
///             ],
///         ),
///     ],
/// );
///
/// let mut scene = Scene::new(800, 600);
/// scene.declare(page);
///
/// let commands = scene.commands().unwrap();
/// assert_eq!(commands.len(), 5); // page, header, body, sidebar, content
///
/// // The content area sits to the right of the 200-wide sidebar, below the
/// // 40-tall header, and fills the rest.
/// let DrawCommand::Rect { x, y, width, height, .. } = &commands[4];
/// assert_eq!((*x, *y, *width, *height), (200, 40, 600, 560));
/// ```
///
/// Names can be built at runtime, and children can come from a `Vec`:
///
/// ```
/// use uilayout::{Container, Direction, Properties, Size, SizeKind, Style};
///
/// let rows: Vec<Container> = (0..3)
///     .map(|i| {
///         Container::new(
///             format!("row-{i}"),
///             Style::default(),
///             Properties::new(Size::new(SizeKind::Grow, 20), Direction::Horizontal),
///             [],
///         )
///     })
///     .collect();
///
/// let list = Container::new("list", Style::default(), Properties::new(Size::grow(), Direction::Vertical), rows);
/// ```
///
/// # Deep nesting
///
/// Containers own their children, and operations on the tree are recursive.
/// See the "Deep nesting" section of [`Scene`](crate::Scene).
#[derive(Debug, Clone)]
pub struct Container {
    /// A label for this container, used in error messages.
    name: Cow<'static, str>,

    /// How this container looks.
    style: Style,

    /// How this container is sized and how it arranges its children.
    properties: Properties,

    /// The child containers, in the order they are placed and drawn.
    children: Vec<Container>,
}

impl Container {
    /// Creates a container.
    ///
    /// # Arguments
    ///
    /// - `name`: a label that appears in [`LayoutError`](crate::LayoutError)
    ///   messages to point at the container that caused the problem. It can be
    ///   a string literal, which costs nothing, or a `String` built at
    ///   runtime. Names have no effect on layout and don't need to be unique,
    ///   though unique ones make errors easier to trace.
    /// - `style`: how the container looks.
    /// - `properties`: how the container is sized, and the axis along which
    ///   `children` are placed. The direction has no effect on a container
    ///   without children.
    /// - `children`: the containers nested inside this one. Pass an empty
    ///   array, `[]`, for none. Anything that converts into a
    ///   `Vec<Container>` works, such as an array or a `Vec`.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        style: Style,
        properties: Properties,
        children: impl Into<Vec<Container>>,
    ) -> Self {
        Self {
            name: name.into(),
            style,
            properties,
            children: children.into(),
        }
    }

    /// Returns the container's name.
    pub(crate) const fn name(&self) -> &Cow<'static, str> {
        &self.name
    }

    /// Returns the container's style.
    pub(crate) const fn style(&self) -> Style {
        self.style
    }

    /// Returns the container's properties.
    pub(crate) const fn properties(&self) -> Properties {
        self.properties
    }

    /// Returns the child containers, in the order they are placed and drawn.
    pub(crate) const fn children(&self) -> &[Container] {
        self.children.as_slice()
    }
}
