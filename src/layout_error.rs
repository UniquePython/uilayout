use std::fmt;

use crate::axis::Axis;

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LayoutError {
    #[non_exhaustive]
    Overflow {
        name: &'static str,
        axis: Axis,
        required: usize,
        available: usize,
    },
    #[non_exhaustive]
    ChildrenOverflow {
        name: &'static str,
        axis: Axis,
        required: usize,
        available: usize,
    },
    #[non_exhaustive]
    ArithmeticOverflow(&'static str),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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
