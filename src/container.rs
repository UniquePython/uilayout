use std::borrow::Cow;

use crate::direction::Direction;
use crate::size::Size;
use crate::style::Style;

#[derive(Debug, Clone)]
pub struct Container {
    name: Cow<'static, str>,
    style: Style,

    size: Size,
    direction: Direction,
    children: Vec<Container>,
}

impl Container {
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        style: Style,
        size: Size,
        direction: Direction,
        children: impl Into<Vec<Container>>,
    ) -> Self {
        Self {
            name: name.into(),
            style,
            size,
            direction,
            children: children.into(),
        }
    }

    pub(crate) const fn name(&self) -> &Cow<'static, str> {
        &self.name
    }

    pub(crate) const fn style(&self) -> Style {
        self.style
    }

    pub(crate) const fn size(&self) -> Size {
        self.size
    }

    pub(crate) const fn direction(&self) -> Direction {
        self.direction
    }

    pub(crate) const fn children(&self) -> &[Container] {
        self.children.as_slice()
    }
}
