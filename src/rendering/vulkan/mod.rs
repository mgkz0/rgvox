pub mod allocator;
pub mod api;
mod command_buffers;
mod devices;
pub mod frame;
mod instance;
mod shaders;
mod surface;
mod textures;

use std::sync::Arc;

use vulkano::{
    device::{Device, Queue},
    instance::Instance,
    pipeline::{GraphicsPipeline, graphics::viewport::Viewport},
    render_pass::RenderPass,
    swapchain::{Surface, Swapchain},
};
use winit::{event_loop::ActiveEventLoop, window::Window};

use crate::rendering::vulkan::{allocator::VulkanAllocator, frame::FrameResource};

pub struct VulkanRender {
    instance: Arc<Instance>,
    surface: Arc<Surface>,
    device: Arc<Device>,
    queue: Arc<Queue>,
    pub allocator: VulkanAllocator,
    frame_rsources: Vec<FrameResource>,
    swapchain: Arc<Swapchain>,
    render_pass: Arc<RenderPass>,
    viewport: Viewport,
    pipeline: Arc<GraphicsPipeline>,
}

impl VulkanRender {
    pub fn new(event_loop: &ActiveEventLoop, window: &Arc<Window>) {
        let instance = Self::init_instance(event_loop).unwrap();
        let surface = Self::init_surface(instance.clone(), window).unwrap();
        let (device, queue) = Self::init_device_with_queue(&surface, &instance).unwrap();
        let allocator = VulkanAllocator::new(device.clone());
    }
}
