//! Turns a computed layout into a flat list of draw commands.

use crate::draw_command::DrawCommand;
use crate::layout::Layout;

/// Appends the draw commands for `layout` and all of its descendants to
/// `commands`.
///
/// The traversal is depth-first and pre-order: a node's own command is pushed
/// first, then the commands for each child's whole subtree, in order. This
/// guarantees that a parent is drawn before its children, and that siblings are
/// drawn in the order they were declared, so later commands paint over earlier
/// ones.
///
/// Every node produces exactly one [`DrawCommand::Rect`], including nodes
/// whose background is fully transparent. Skipping those is left to the
/// renderer.
///
/// This function is recursive, so the call depth equals the depth of the
/// layout tree.
fn collect_draw_commands(layout: &Layout, commands: &mut Vec<DrawCommand>) {
    commands.push(DrawCommand::Rect {
        x: layout.position().x(),
        y: layout.position().y(),
        width: layout.size().width(),
        height: layout.size().height(),
        color: layout.style().background_color(),
    });

    for child in layout.children() {
        collect_draw_commands(child, commands);
    }
}

/// Produces the draw commands for a computed layout.
///
/// The returned commands are in painting order: executing them from first to
/// last draws parents before their children, and siblings in declaration
/// order. See [`collect_draw_commands`] for the exact traversal.
///
/// Called by [`Scene::commands`](crate::Scene::commands) after layout has
/// succeeded, so it cannot fail.
pub(crate) fn generate_draw_commands(layout: &Layout) -> Vec<DrawCommand> {
    let mut commands = Vec::new();
    collect_draw_commands(layout, &mut commands);
    commands
}
