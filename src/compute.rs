//! The layout algorithm: resolves a container tree's requested sizes into
//! concrete positions and sizes.
//!
//! Layout is a single top-down, depth-first pass. [`compute`] first resolves
//! the root's own size against the viewport, which is the only place where
//! the space on offer comes from outside the tree. [`layout_container`] then takes
//! a container whose size is already known, divides its main axis among its
//! children and recurses into each of them in order, handing every child its
//! resolved size. See [`Container`] for the user-facing description of the
//! rules.

use std::borrow::Cow;

use crate::axis::Axis;
use crate::computed_size::ComputedSize;
use crate::container::Container;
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

/// Lays out a container whose size is already known, and, recursively,
/// everything inside it.
///
/// `size` is the container's resolved width and height, and `origin` is where
/// its top-left corner goes, as an absolute position in the scene. The caller
/// is responsible for resolving the container's own requested size: [`compute`]
/// does it for the root, and a parent does it for each of its children.
///
/// The steps are:
///
/// 1. Resolve each child's size along the container's main axis with
///    [`distribute_main_axis`].
/// 2. Walk the children in order. For each one, resolve its size along the
///    cross axis against the container's cross size, place it at the current
///    offset along the main axis, lay it out recursively, and advance the
///    offset by the child's main-axis size.
///
/// Children are placed edge to edge starting at the container's origin. Each
/// child's absolute position is derived from the container's `origin`, so the
/// positions in the returned [`Layout`] are absolute, not relative to the
/// parent.
///
/// # Errors
///
/// - [`LayoutError::ChildrenOverflow`] if the children's constant sizes along
///   the main axis add up to more than the container's size.
/// - [`LayoutError::Overflow`] if a child's constant size across the main axis
///   is larger than the container's cross size.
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
fn layout_container(
    container: &Container,
    size: ComputedSize,
    origin: Position,
) -> Result<Layout, LayoutError> {
    let main_axis = container.properties().direction().main_axis();
    let cross_axis = main_axis.cross();

    let main_sizes: Vec<SizeKind> = container
        .children()
        .iter()
        .map(|child| child.properties().size().along(main_axis))
        .collect();

    let main_available = size.along(main_axis);
    let cross_available = size.along(cross_axis);

    let main_resolved: Vec<usize> =
        distribute_main_axis(container.name(), main_axis, main_available, &main_sizes)?;

    let mut offset: usize = 0;
    let mut children_layouts: Vec<Layout> = Vec::with_capacity(container.children().len());

    for (child, &resolved_main_size) in container.children().iter().zip(&main_resolved) {
        let resolved_cross_size =
            resolve_dimension(child.properties().size().along(cross_axis), cross_available)
                .map_err(|(required, available)| LayoutError::Overflow {
                    name: child.name().clone(),
                    axis: cross_axis,
                    required,
                    available,
                })?;

        let child_origin = origin.advance(main_axis, offset)?;

        let child_layout = layout_container(
            child,
            ComputedSize::from_axes(main_axis, resolved_main_size, resolved_cross_size),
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
        size,
        children_layouts,
    ))
}

/// Lays out a whole container tree inside a viewport.
///
/// `root` is treated like a child of an invisible parent exactly the size of
/// `viewport`: a `Grow` root fills the viewport, and a constant root must fit
/// inside it. The root is placed at `(0, 0)`.
///
/// This is the only place where a container's own size is resolved against
/// space that comes from outside the tree. Everything below the root is
/// handled by [`layout_container`], which receives sizes that are already
/// resolved.
///
/// Returns the computed layout of the whole tree, with absolute positions.
///
/// # Errors
///
/// - [`LayoutError::Overflow`] if the root's constant width or height is
///   larger than the viewport's. The width is checked first.
/// - Anything [`layout_container`] can return, if something inside the tree doesn't
///   fit.
///
/// If anything doesn't fit, no layout is returned.
pub(crate) fn compute(root: &Container, viewport: ComputedSize) -> Result<Layout, LayoutError> {
    let width = resolve_dimension(root.properties().size().width(), viewport.width()).map_err(
        |(required, available)| LayoutError::Overflow {
            name: root.name().clone(),
            axis: Axis::Width,
            required,
            available,
        },
    )?;

    let height = resolve_dimension(root.properties().size().height(), viewport.height()).map_err(
        |(required, available)| LayoutError::Overflow {
            name: root.name().clone(),
            axis: Axis::Height,
            required,
            available,
        },
    )?;

    layout_container(root, ComputedSize::new(width, height), Position::new(0, 0))
}
