use crate::compute::compute;
use crate::computed_size::ComputedSize;
use crate::container::Container;
use crate::draw::generate_draw_commands;
use crate::draw_command::DrawCommand;
use crate::layout_error::LayoutError;

pub(crate) struct Scene {
    viewport: ComputedSize,
    root: Option<Container>,
}

impl Scene {
    pub(crate) const fn new(width: usize, height: usize) -> Self {
        Self {
            viewport: ComputedSize::new(width, height),
            root: None,
        }
    }

    pub(crate) const fn resize(&mut self, width: usize, height: usize) {
        self.viewport = ComputedSize::new(width, height);
    }

    pub(crate) fn declare(&mut self, root: Container) {
        self.root = Some(root);
    }

    pub(crate) fn commands(&self) -> Result<Vec<DrawCommand>, LayoutError> {
        match &self.root {
            None => Ok(Vec::new()),
            Some(root) => {
                let layout = compute(root, self.viewport)?;
                Ok(generate_draw_commands(&layout))
            }
        }
    }
}
