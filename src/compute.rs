use crate::computed_size::ComputedSize;
use crate::container::Container;
use crate::layout::Layout;
use crate::layout_error::LayoutError;
use crate::position::Position;
use crate::sizekind::SizeKind;

pub(crate) fn compute(root: &Container) -> Result<Layout, LayoutError> {
    let SizeKind::Constant(width) = root.size().width() else {
        return Err(LayoutError::NonConstantRoot(root.name()));
    };

    let SizeKind::Constant(height) = root.size().height() else {
        return Err(LayoutError::NonConstantRoot(root.name()));
    };

    compute_container(root, ComputedSize::new(width, height), Position::new(0, 0))
}

fn compute_container(
    container: &Container,
    available: ComputedSize,
    origin: Position,
) -> Result<Layout, LayoutError> {
    todo!()
}
