//! The layout algorithm: resolves a container tree's requested sizes into
//! concrete positions and sizes.
//!
//! Layout is a single top-down, depth-first pass. Each container is given the
//! space available to it, resolves its own size against that space, then
//! divides its main axis among its children and recurses into each of them in
//! order. See [`Container`] for the user-facing description of the rules.

use std::borrow::Cow;

use crate::axis::Axis;
use crate::computed_size::ComputedSize;
use crate::container::Container;
use crate::direction::Direction;
use crate::layout::Layout;
use crate::layout_error::LayoutError;
use crate::position::Position;
use crate::sizekind::SizeKind;

/// Resolves one requested dimension against the space available for it.
///
/// - [`SizeKind::Constant`] resolves to its own value, as long as it fits.
/// - [`SizeKind::Grow`] resolves to all of `available`.
///
/// # Errors
///
/// If a constant is larger than `available`, returns `Err((required,
/// available))`: the size that was asked for and the size that was on offer.
/// It returns a bare pair instead of a [`LayoutError`] because this function
/// doesn't know the container's name or the axis; callers wrap the pair into
/// [`LayoutError::Overflow`].
const fn resolve_dimension(required: SizeKind, available: usize) -> Result<usize, (usize, usize)> {
    match required {
        SizeKind::Constant(n) if n > available => Err((n, available)),
        SizeKind::Constant(n) => Ok(n),
        SizeKind::Grow => Ok(available),
    }
}

/// Totals up what a container's children ask for along its main axis.
///
/// Returns `(used, grow_count)`: the sum of all
/// [`Constant`](SizeKind::Constant) sizes, and the number of
/// [`Grow`](SizeKind::Grow) children. `required` holds each child's size
/// along the main axis, in child order.
///
/// # Errors
///
/// Returns [`LayoutError::ArithmeticOverflow`] if either total overflows
/// `usize`. Summing constants is the realistic case: two children asking for
/// `usize::MAX` each are enough.
fn calculate_requirements(required: &[SizeKind]) -> Result<(usize, usize), LayoutError> {
    let mut used = 0usize;
    let mut grow_count = 0usize;

    for sizekind in required {
        match sizekind {
            SizeKind::Constant(n) => {
                used = used.checked_add(*n).ok_or(LayoutError::ArithmeticOverflow(
                    "summing constant sizes".into(),
                ))?;
            }
            SizeKind::Grow => {
                grow_count = grow_count
                    .checked_add(1)
                    .ok_or(LayoutError::ArithmeticOverflow(
                        "counting grow children".into(),
                    ))?;
            }
        }
    }

    Ok((used, grow_count))
}

/// Turns each child's requested main-axis size into a concrete number, sharing
/// `leftover` among the growing children.
///
/// `required` holds each child's size along the main axis, in child order.
/// `leftover` is the space remaining after all constants have been taken, and
/// `grow_count` is the number of [`Grow`](SizeKind::Grow) entries in
/// `required`.
///
/// The returned `Vec` has one entry per child, in the same order:
///
/// - a constant child gets exactly what it asked for;
/// - every `Grow` child gets `leftover / grow_count`, and the **last** `Grow`
///   child also gets `leftover % grow_count`, so the shares add up to exactly
///   `leftover`.
///
/// If there are no `Grow` children, `leftover` is simply left unused.
///
/// # Errors
///
/// Returns [`LayoutError::ArithmeticOverflow`] if the count of `Grow`
/// children seen so far overflows `usize`.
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
                        "counting grow children seen".into(),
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

/// Divides a container's main axis among its children.
///
/// `name` and `axis` identify the container and its main axis, for use in
/// errors. `available` is the container's size along that axis, and
/// `required` holds each child's requested size along it, in child order.
///
/// Returns one resolved size per child, in the same order. Together they add
/// up to `available` whenever at least one child grows. If none do, they add
/// up to the sum of the constants, which may be less than `available`.
///
/// # Errors
///
/// - [`LayoutError::ChildrenOverflow`], naming `name`, if the constant sizes
///   add up to more than `available`.
/// - [`LayoutError::ArithmeticOverflow`] if one of the calculations overflows
///   `usize`.
fn distribute_main_axis(
    name: &Cow<'static, str>,
    axis: Axis,
    available: usize,
    required: &[SizeKind],
) -> Result<Vec<usize>, LayoutError> {
    let (used, grow_count) = calculate_requirements(required)?;

    let leftover = available
        .checked_sub(used)
        .ok_or(LayoutError::ChildrenOverflow {
            name: name.clone(),
            axis,
            required: used,
            available,
        })?;

    distribute_space(required, leftover, grow_count)
}

/// Lays out a container and, recursively, everything inside it.
///
/// `available` is the space the container has been given, and `origin` is where
/// its top-left corner goes, as an absolute position in the scene.
///
/// The steps are:
///
/// 1. Resolve the container's own width and height against `available`.
/// 2. Resolve each child's size along the container's main axis with
///    [`distribute_main_axis`].
/// 3. Walk the children in order. For each one, resolve its size along the
///    cross axis against the container's cross size, place it at the current
///    offset along the main axis, lay it out recursively, and advance the
///    offset by the child's main-axis size.
///
/// Children are placed edge to edge starting at the container's origin. Each
/// child's absolute position is derived from the container's `origin`, so the
/// positions in the returned [`Layout`] are absolute, not relative to the
/// parent.
///
/// Note that a child is handed its already-resolved size as its `available`
/// space. Resolving its own size against that therefore gives the same size
/// back, so for anything but the root, step 1 never changes the result. The
/// root is the only container whose `available` space comes from outside, the
/// scene's viewport.
///
/// # Errors
///
/// - [`LayoutError::Overflow`] if the container's own constant size doesn't
///   fit in `available` (only possible for the root), or if a child's constant
///   size across the main axis is larger than the container's cross size.
/// - [`LayoutError::ChildrenOverflow`] if the children's constant sizes along
///   the main axis add up to more than the container's size.
/// - [`LayoutError::ArithmeticOverflow`] if a calculation overflows `usize`.
///
/// Only the first problem found is reported. A container's main-axis check
/// comes first, then its children in order: for each child, the cross-axis
/// check, then everything inside the child, then on to the next sibling.
///
/// # Recursion
///
/// This function calls itself once per child, so the call depth equals the
/// depth of the tree.
fn compute_container(
    container: &Container,
    available: ComputedSize,
    origin: Position,
) -> Result<Layout, LayoutError> {
    let width = resolve_dimension(container.size().width(), available.width()).map_err(
        |(required, available)| LayoutError::Overflow {
            name: container.name().clone(),
            axis: Axis::Width,
            required,
            available,
        },
    )?;

    let height = resolve_dimension(container.size().height(), available.height()).map_err(
        |(required, available)| LayoutError::Overflow {
            name: container.name().clone(),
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
                    name: child.name().clone(),
                    axis: Axis::Height,
                    required,
                    available,
                })?,
            Direction::Vertical => resolve_dimension(child.size().width(), cross_available)
                .map_err(|(required, available)| LayoutError::Overflow {
                    name: child.name().clone(),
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
                    .ok_or(LayoutError::ArithmeticOverflow(
                        "accumulating x position".into(),
                    ))?,
                origin.y(),
            )
        } else {
            Position::new(
                origin.x(),
                origin
                    .y()
                    .checked_add(offset)
                    .ok_or(LayoutError::ArithmeticOverflow(
                        "accumulating y position".into(),
                    ))?,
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
                "accumulating main axis offset".into(),
            ))?;
    }

    Ok(Layout::new(
        container.style(),
        origin,
        computed_size,
        children_layouts,
    ))
}

/// Lays out a whole container tree inside a viewport.
///
/// `root` is treated like a child of an invisible parent exactly the size of
/// `viewport`: a `Grow` root fills the viewport, and a constant root must fit
/// inside it. The root is placed at `(0, 0)`.
///
/// Returns the computed layout of the whole tree, with absolute positions.
///
/// # Errors
///
/// See [`compute_container`]. If anything in the tree doesn't fit, no layout
/// is returned.
pub(crate) fn compute(root: &Container, viewport: ComputedSize) -> Result<Layout, LayoutError> {
    compute_container(root, viewport, Position::new(0, 0))
}
