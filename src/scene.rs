use crate::compute::compute;
use crate::computed_size::ComputedSize;
use crate::container::Container;
use crate::draw::generate_draw_commands;
use crate::draw_command::DrawCommand;
use crate::layout_error::LayoutError;

#[derive(Debug)]
pub struct Scene {
    viewport: ComputedSize,
    root: Option<Container>,
}

impl Scene {
    pub const fn new(width: usize, height: usize) -> Self {
        Self {
            viewport: ComputedSize::new(width, height),
            root: None,
        }
    }

    pub const fn resize(&mut self, width: usize, height: usize) {
        self.viewport = ComputedSize::new(width, height);
    }

    pub fn declare(&mut self, root: Container) {
        self.root = Some(root);
    }

    pub fn commands(&self) -> Result<Vec<DrawCommand>, LayoutError> {
        match &self.root {
            None => Ok(Vec::new()),
            Some(root) => {
                let layout = compute(root, self.viewport)?;
                Ok(generate_draw_commands(&layout))
            }
        }
    }
}
