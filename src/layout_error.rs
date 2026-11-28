use std::fmt;

use crate::axis::Axis;

#[derive(Debug)]
pub(crate) enum LayoutError {
    NonConstantRoot(&'static str),
    Overflow {
        name: &'static str,
        axis: Axis,
        required: usize,
        available: usize,
    },
    ChildrenOverflow {
        name: &'static str,
        axis: Axis,
        required: usize,
        available: usize,
    },
    ArithmeticOverflow(&'static str),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::NonConstantRoot(name) => {
                write!(f, "{name} (root) does not have constant width and height")
            }
            LayoutError::Overflow {
                name,
                axis,
                required,
                available,
            } => {
                write!(
                    f,
                    "{name} requires {required} units of {axis}, but only {available} are available"
                )
            }
            LayoutError::ChildrenOverflow {
                name,
                axis,
                required,
                available,
            } => {
                write!(
                    f,
                    "{name}'s children require {required} units of {axis} combined, but only {available} are available"
                )
            }
            LayoutError::ArithmeticOverflow(context) => {
                write!(f, "arithmetic overflow while computing layout: {context}")
            }
        }
    }
}

impl std::error::Error for LayoutError {}
