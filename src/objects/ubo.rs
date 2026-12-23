use glam::Mat4;
use vulkano::buffer::BufferContents;

#[repr(C)]
#[derive(BufferContents, Clone, Copy)]
pub struct ObjectUBO {
    pub model: [[f32; 4]; 4],
}

impl ObjectUBO {
    pub fn new(model: Mat4) -> Self {
        Self {
            model: model.to_cols_array_2d(),
        }
    }
}

#[repr(C)]
#[derive(BufferContents, Clone, Copy)]
pub struct CameraUBO {
    pub view: [[f32; 4]; 4],
    pub proj: [[f32; 4]; 4],
}

impl CameraUBO {
    pub fn new(view: Mat4, proj: Mat4) -> Self {
        Self {
            view: view.to_cols_array_2d(),
            proj: proj.to_cols_array_2d(),
        }
    }
}
