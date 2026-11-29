//! The entry point of the crate: a scene that turns a container tree into draw
//! commands.

use crate::compute::compute;
use crate::computed_size::ComputedSize;
use crate::container::Container;
use crate::draw::generate_draw_commands;
use crate::draw_command::DrawCommand;
use crate::layout_error::LayoutError;

/// A viewport plus the [`Container`] tree to lay out inside it.
///
/// This is the type most users interact with. Create a scene with the size of
/// the area you are drawing into, declare a root container, and ask for the
/// draw commands:
///
/// 1. [`Scene::new`] sets the viewport.
/// 2. [`Scene::declare`] sets the root container.
/// 3. [`Scene::commands`] lays the tree out and returns [`DrawCommand`]s.
///
/// The viewport is the one fixed size in the system. The root container is laid
/// out inside it exactly like any other child inside its parent, so the root
/// may be [`SizeKind::Grow`](crate::SizeKind::Grow) to fill the viewport, or a
/// constant size that fits inside it. The root is placed at `(0, 0)`.
///
/// A scene with no root declared draws nothing: its commands are an empty
/// list.
///
/// Nothing is cached. Every call to [`Scene::commands`] lays the tree out from
/// scratch, so changing the root or the viewport can never leave stale results
/// behind. If you need the commands repeatedly without changing anything,
/// keep the returned `Vec` instead of calling `commands` again.
///
/// # Deep nesting
///
/// Layout and command generation visit the tree recursively, using one level
/// of call stack per level of nesting. Realistic interfaces are nowhere near a
/// problem, but a tree nested tens of thousands of levels deep (the exact
/// limit depends on the platform and the thread's stack size) can overflow the
/// stack and abort the program. The same applies to cloning, dropping and
/// debug-printing such a tree.
///
/// # Examples
///
/// ```
/// use uilayout::{Color, Container, Direction, DrawCommand, Properties, Scene, Size, SizeKind, Style};
///
/// let mut scene = Scene::new(800, 600);
///
/// scene.declare(Container::new(
///     "root",
///     Style::new(Color::WHITE),
///     Properties::new(Size::grow(), Direction::Vertical),
///     [
///         // A 64-unit-tall header that spans the full width.
///         Container::new(
///             "header",
///             Style::new(Color::BLUE),
///             Properties::new(Size::new(SizeKind::Grow, 64), Direction::Horizontal),
///             [],
///         ),
///         // The body takes whatever height is left.
///         Container::new(
///             "body",
///             Style::default(),
///             Properties::new(Size::grow(), Direction::Horizontal),
///             [],
///         ),
///     ],
/// ));
///
/// let commands = scene.commands().unwrap();
/// assert_eq!(commands.len(), 3); // root, header, body
///
/// let DrawCommand::Rect { y, height, .. } = &commands[2];
/// assert_eq!((*y, *height), (64, 536));
/// ```
#[derive(Debug)]
pub struct Scene {
    /// The size of the area the root container is laid out inside.
    viewport: ComputedSize,

    /// The root of the container tree, or `None` if nothing has been declared.
    root: Option<Container>,
}

impl Scene {
    /// Creates an empty scene with a viewport of `width` by `height` units.
    ///
    /// Units are unspecified: pixels, terminal cells, or whatever your
    /// renderer uses. The scene has no root until you call [`Scene::declare`].
    #[must_use]
    pub const fn new(width: usize, height: usize) -> Self {
        Self {
            viewport: ComputedSize::new(width, height),
            root: None,
        }
    }

    /// Changes the viewport to `width` by `height` units.
    ///
    /// The declared root is kept. Nothing is recomputed here; the new size
    /// takes effect the next time [`Scene::commands`] is called, which is
    /// useful for reacting to a window being resized.
    pub const fn resize(&mut self, width: usize, height: usize) {
        self.viewport = ComputedSize::new(width, height);
    }

    /// Sets the root container, replacing any root declared before.
    ///
    /// The root's children, and theirs, come along with it: the whole tree is
    /// stored in the scene.
    pub fn declare(&mut self, root: Container) {
        self.root = Some(root);
    }

    /// Lays out the declared tree inside the viewport and returns the draw
    /// commands for it.
    ///
    /// The commands are in painting order: a parent comes before its children,
    /// and siblings come in the order they were declared. Executing them from
    /// first to last, with later commands painting over earlier ones, produces
    /// the finished picture. If no root has been declared, the result is an
    /// empty `Vec`.
    ///
    /// Layout is computed from scratch on every call.
    ///
    /// # Errors
    ///
    /// Returns a [`LayoutError`] if the tree cannot fit:
    ///
    /// - [`LayoutError::Overflow`]: a container, including the root, asks for
    ///   a constant size larger than the space available to it.
    /// - [`LayoutError::ChildrenOverflow`]: the constant-sized children of a
    ///   container add up to more than that container's size along its main
    ///   axis.
    /// - [`LayoutError::ArithmeticOverflow`]: a size or position calculation
    ///   overflowed `usize`, which takes absurdly large sizes to trigger.
    ///
    /// No partial result is returned on error.
    pub fn commands(&self) -> Result<Vec<DrawCommand>, LayoutError> {
        match &self.root {
            None => Ok(Vec::new()),
            Some(root) => {
                let layout = compute(root, self.viewport)?;
                Ok(generate_draw_commands(&layout))
            }
        }
    }
}
