use crate::sizekind::SizeKind;

pub(crate) struct Size {
    width: SizeKind,
    height: SizeKind,
}

impl Size {
    pub(crate) fn new(width: SizeKind, height: SizeKind) -> Self {
        Self { width, height }
    }
}
