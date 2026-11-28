use crate::draw_command::DrawCommand;
use crate::layout::Layout;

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

pub(crate) fn generate_draw_commands(layout: &Layout) -> Vec<DrawCommand> {
    let mut commands = Vec::new();
    collect_draw_commands(layout, &mut commands);
    commands
}
