use crate::axis::Axis;
use crate::computed_size::ComputedSize;
use crate::container::Container;
use crate::direction::Direction;
use crate::layout::Layout;
use crate::layout_error::LayoutError;
use crate::position::Position;
use crate::sizekind::SizeKind;

fn resolve_dimension(required: SizeKind, available: usize) -> Result<usize, (usize, usize)> {
    match required {
        SizeKind::Constant(n) if n > available => Err((n, available)),
        SizeKind::Constant(n) => Ok(n),
        SizeKind::Grow => Ok(available),
    }
}

fn calculate_requirements(required: &[SizeKind]) -> Result<(usize, usize), LayoutError> {
    let mut used = 0usize;
    let mut grow_count = 0usize;

    for sizekind in required {
        match sizekind {
            SizeKind::Constant(n) => {
                used = used
                    .checked_add(*n)
                    .ok_or(LayoutError::ArithmeticOverflow("summing constant sizes"))?;
            }
            SizeKind::Grow => {
                grow_count = grow_count
                    .checked_add(1)
                    .ok_or(LayoutError::ArithmeticOverflow("counting grow children"))?;
            }
        }
    }

    Ok((used, grow_count))
}

fn distribute_space(
    required: &[SizeKind],
    leftover: usize,
    grow_count: usize,
) -> Result<Vec<usize>, LayoutError> {
    let (share, remainder) = if grow_count == 0 {
        (0, 0)
    } else {
        (leftover / grow_count, leftover % grow_count)
    };

    let mut distributed = Vec::with_capacity(required.len());
    let mut grows_seen = 0usize;

    for sizekind in required {
        match sizekind {
            SizeKind::Constant(n) => distributed.push(*n),
            SizeKind::Grow => {
                grows_seen = grows_seen
                    .checked_add(1)
                    .ok_or(LayoutError::ArithmeticOverflow(
                        "counting grow children seen",
                    ))?;

                let size = if grows_seen == grow_count {
                    share + remainder
                } else {
                    share
                };

                distributed.push(size);
            }
        }
    }

    Ok(distributed)
}

fn distribute_main_axis(
    name: &'static str,
    axis: Axis,
    available: usize,
    required: &[SizeKind],
) -> Result<Vec<usize>, LayoutError> {
    let (used, grow_count) = calculate_requirements(required)?;

    let leftover = available
        .checked_sub(used)
        .ok_or(LayoutError::ChildrenOverflow {
            name,
            axis,
            required: used,
            available,
        })?;

    distribute_space(required, leftover, grow_count)
}

fn compute_container(
    container: &Container,
    available: ComputedSize,
    origin: Position,
) -> Result<Layout, LayoutError> {
    let width = resolve_dimension(container.size().width(), available.width()).map_err(
        |(required, available)| LayoutError::Overflow {
            name: container.name(),
            axis: Axis::Width,
            required,
            available,
        },
    )?;

    let height = resolve_dimension(container.size().height(), available.height()).map_err(
        |(required, available)| LayoutError::Overflow {
            name: container.name(),
            axis: Axis::Height,
            required,
            available,
        },
    )?;

    let computed_size = ComputedSize::new(width, height);

    let is_horizontal = matches!(container.direction(), Direction::Horizontal);

    let main_sizes: Vec<SizeKind> = if is_horizontal {
        container
            .children()
            .iter()
            .map(|child| child.size().width())
            .collect()
    } else {
        container
            .children()
            .iter()
            .map(|child| child.size().height())
            .collect()
    };

    let main_available = if is_horizontal { width } else { height };
    let cross_available = if is_horizontal { height } else { width };
    let main_axis = if is_horizontal {
        Axis::Width
    } else {
        Axis::Height
    };

    let main_resolved: Vec<usize> =
        distribute_main_axis(container.name(), main_axis, main_available, &main_sizes)?;

    let mut offset: usize = 0;
    let mut children_layouts: Vec<Layout> = Vec::with_capacity(container.children().len());

    for (idx, child) in container.children().iter().enumerate() {
        let resolved_main_size = main_resolved[idx];

        let resolved_cross_size = match container.direction() {
            Direction::Horizontal => resolve_dimension(child.size().height(), cross_available)
                .map_err(|(required, available)| LayoutError::Overflow {
                    name: child.name(),
                    axis: Axis::Height,
                    required,
                    available,
                })?,
            Direction::Vertical => resolve_dimension(child.size().width(), cross_available)
                .map_err(|(required, available)| LayoutError::Overflow {
                    name: child.name(),
                    axis: Axis::Width,
                    required,
                    available,
                })?,
        };

        let (child_width, child_height) = if is_horizontal {
            (resolved_main_size, resolved_cross_size)
        } else {
            (resolved_cross_size, resolved_main_size)
        };

        let child_origin = if is_horizontal {
            Position::new(
                origin
                    .x()
                    .checked_add(offset)
                    .ok_or(LayoutError::ArithmeticOverflow("accumulating x position"))?,
                origin.y(),
            )
        } else {
            Position::new(
                origin.x(),
                origin
                    .y()
                    .checked_add(offset)
                    .ok_or(LayoutError::ArithmeticOverflow("accumulating y position"))?,
            )
        };

        let child_layout = compute_container(
            child,
            ComputedSize::new(child_width, child_height),
            child_origin,
        )?;

        children_layouts.push(child_layout);

        offset = offset
            .checked_add(resolved_main_size)
            .ok_or(LayoutError::ArithmeticOverflow(
                "accumulating main axis offset",
            ))?;
    }

    Ok(Layout::new(
        container.style(),
        origin,
        computed_size,
        children_layouts,
    ))
}

pub(crate) fn compute(root: &Container) -> Result<Layout, LayoutError> {
    let SizeKind::Constant(width) = root.size().width() else {
        return Err(LayoutError::NonConstantRoot(root.name()));
    };

    let SizeKind::Constant(height) = root.size().height() else {
        return Err(LayoutError::NonConstantRoot(root.name()));
    };

    compute_container(root, ComputedSize::new(width, height), Position::new(0, 0))
}
