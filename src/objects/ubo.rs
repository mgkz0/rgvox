use glam::Mat4;
use vulkano::buffer::BufferContents;

use crate::objects::{GO, camera::Camera};

#[repr(C)]
#[derive(BufferContents, Clone, Copy)]
pub struct UBO {
    model: [[f32; 4]; 4],
    view: [[f32; 4]; 4],
    proj: [[f32; 4]; 4],
}

impl UBO {
    pub fn new(model: Mat4, view: Mat4, proj: Mat4) -> Self {
        Self {
            model: model.to_cols_array_2d(),
            view: view.to_cols_array_2d(),
            proj: proj.to_cols_array_2d(),
        }
    }
}
