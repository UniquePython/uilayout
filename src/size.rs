use crate::sizekind::SizeKind;

#[derive(Debug, Clone, Copy)]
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

    pub(crate) const fn width(&self) -> SizeKind {
        self.width
    }

    pub(crate) const fn height(&self) -> SizeKind {
        self.height
    }
}
