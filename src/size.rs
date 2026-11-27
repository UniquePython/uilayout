use crate::sizekind::SizeKind;

pub(crate) struct Size {
    width: SizeKind,
    height: SizeKind,
}

impl Size {
    pub(crate) fn new(width: impl Into<SizeKind>, height: impl Into<SizeKind>) -> Self {
        Self {
            width: width.into(),
            height: height.into(),
        }
    }

    pub(crate) fn grow() -> Self {
        Self::new(SizeKind::Grow, SizeKind::Grow)
    }
}
