use std::fmt;

#[derive(Debug)]
pub(crate) enum LayoutError {
    NonConstantRoot(&'static str),
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::NonConstantRoot(name) => {
                write!(f, "{name} (root) does not have constant width and height")
            }
        }
    }
}

impl std::error::Error for LayoutError {}
