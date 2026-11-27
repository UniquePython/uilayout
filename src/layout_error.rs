use std::fmt;

use crate::direction::Direction;

#[derive(Debug)]
pub(crate) enum LayoutError {
    NonConstantRoot(&'static str),
    ChildOverflowsParent {
        name: &'static str,
        /// The axis along which the children don't fit.
        direction: Direction,
        required: usize,
        available: usize,
    },
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::NonConstantRoot(name) => {
                write!(f, "{name} (root) does not have constant width and height")
            }
            LayoutError::ChildOverflowsParent {
                name,
                direction,
                required,
                available,
            } => {
                let dimension = match direction {
                    Direction::Horizontal => "width",
                    Direction::Vertical => "height",
                };

                write!(
                    f,
                    "{name} has {available} units of {dimension}, children require {required} units"
                )
            }
        }
    }
}

impl std::error::Error for LayoutError {}
