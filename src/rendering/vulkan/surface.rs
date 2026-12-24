use crate::rendering::{GraphicsError, vulkan::VulkanRender};
use std::sync::Arc;
use vulkano::{instance::Instance, swapchain::Surface};
use winit::window::Window;

impl VulkanRender {
    pub fn init_surface(
        instance: Arc<Instance>,
        window: &Arc<Window>,
    ) -> Result<Arc<Surface>, GraphicsError> {
        let surface = Surface::from_window(instance, window.clone())
            .map_err(|_| GraphicsError::FailedInit)?;
        Ok(surface)
    }
}
