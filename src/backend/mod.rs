use std::sync::Arc;
use thiserror::Error;
use winit::{dpi::PhysicalSize, window::Window};

use crate::objects::{GO, camera::Camera};

pub mod vulkan;

// later add another backends here like OpenGL

pub enum BackendType {
    Vulkan,
}

#[derive(Debug, Error)]
pub enum GraphicsError {
    #[error("No valid physical device found")]
    NoDevice,
    #[error("No valid graphics queue family found")]
    NoGraphics,
    #[error("Failed to initialize backend")]
    FailedInit,
    #[error("No valid queues found")]
    NoQueues,
    #[error("No library for graphics backend found")]
    NoLibrary,
}

pub trait GraphicsBackend {
    fn init_from_runtime(
        &mut self,
        window: &Arc<Window>,
        objects: &[GO],
        camera: &Camera,
    ) -> Result<(), GraphicsError>;

    fn resize(&mut self, size: PhysicalSize<u32>, objects: &[GO], camera: &Camera);

    fn draw(&mut self, objects: &[GO], camera: &Camera, size: PhysicalSize<u32>);
}
