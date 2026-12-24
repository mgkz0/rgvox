use std::sync::Arc;

use vulkano::{
    device::Device,
    image::{Image, ImageUsage},
    swapchain::{Surface, Swapchain, SwapchainCreateInfo},
};
use winit::dpi::PhysicalSize;

use crate::rendering::vulkan::VulkanRender;

impl VulkanRender {
    fn get_swapchain_create_info(
        size: PhysicalSize<u32>,
        device: &Arc<Device>,
        surface: &Arc<Surface>,
    ) -> SwapchainCreateInfo {
        let phys_device = device.physical_device();

        let caps = phys_device
            .surface_capabilities(&surface, Default::default())
            .unwrap();
        let composite_alpha = caps.supported_composite_alpha.into_iter().next().unwrap();
        let image_format = phys_device
            .surface_formats(&surface, Default::default())
            .unwrap()[0]
            .0;
        SwapchainCreateInfo {
            min_image_count: caps.min_image_count + 1,
            image_format,
            image_extent: size.into(),
            image_usage: ImageUsage::COLOR_ATTACHMENT,
            composite_alpha,
            ..Default::default()
        }
    }

    pub fn recreate_swapchain(
        &mut self,
        size: PhysicalSize<u32>,
        device: Arc<Device>,
        surface: Arc<Surface>,
    ) -> (Arc<Swapchain>, Vec<Arc<Image>>) {
        let create_info = Self::get_swapchain_create_info(size, &device, &surface);
        self.swapchain.recreate(create_info).unwrap()
    }

    pub fn init_swapchain_and_color_images(
        size: PhysicalSize<u32>,
        device: Arc<Device>,
        surface: Arc<Surface>,
    ) -> (Arc<Swapchain>, Vec<Arc<Image>>) {
        let create_info = Self::get_swapchain_create_info(size, &device, &surface);
        Swapchain::new(device, surface, create_info).unwrap()
    }
}
