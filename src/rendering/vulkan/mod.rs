pub mod allocator;
pub mod api;
mod devices;
pub mod frame_resources;
pub mod gpu_objects;
mod instance;
mod pipeline;
mod shaders;
mod surface;
mod swapchain;
mod textures;

use std::{collections::HashMap, sync::Arc};

use vulkano::{
    descriptor_set::layout::DescriptorSetLayout,
    device::{Device, Queue},
    image::Image,
    instance::Instance,
    pipeline::{GraphicsPipeline, Pipeline, graphics::viewport::Viewport},
    render_pass::RenderPass,
    swapchain::{Surface, Swapchain},
};
use winit::{event_loop::ActiveEventLoop, window::Window};

use crate::{
    backend::vulkan::gpu_object::{GPUCamera, GPUObject},
    objects::{GO, ObjectId, camera::Camera},
    rendering::vulkan::{allocator::VulkanAllocator, frame_resources::FrameResource},
};

pub struct VulkanRender {
    instance: Arc<Instance>,
    surface: Arc<Surface>,
    device: Arc<Device>,
    queue: Arc<Queue>,
    pub allocator: VulkanAllocator,
    frame_resources: Vec<FrameResource>,
    swapchain: Arc<Swapchain>,
    render_pass: Arc<RenderPass>,
    viewport: Viewport,
    pipeline: Arc<GraphicsPipeline>,
    gpu_objects: HashMap<ObjectId, GPUObject>,
    gpu_camera: Option<GPUCamera>,
}

impl VulkanRender {
    /// return Raw Renderer without objects + all created swapchain color images
    pub fn raw(event_loop: &ActiveEventLoop, window: &Arc<Window>) -> (Self, Vec<Arc<Image>>) {
        let instance = Self::init_instance(event_loop).unwrap();
        let surface = Self::init_surface(instance.clone(), window).unwrap();
        let (device, queue) = Self::init_device_with_queue(&surface, &instance).unwrap();
        let allocator = VulkanAllocator::new(device.clone());
        let (swapchain, color_images) = Self::init_swapchain_and_color_images(
            window.inner_size(),
            device.clone(),
            surface.clone(),
        );
        let render_pass = Self::create_render_pass(device.clone(), swapchain.clone());
        let viewport = Self::create_viewport(window.inner_size());
        let pipeline = Self::create_pipeline(device.clone(), render_pass.clone(), viewport.clone());
        let renderer = Self {
            instance,
            surface,
            device,
            queue,
            allocator,
            swapchain,
            render_pass,
            viewport,
            pipeline,
            frame_resources: Vec::new(),
            gpu_objects: HashMap::new(),
            gpu_camera: None,
        };
        (renderer, color_images)
    }
    /// return ready Renderer with created resources
    pub fn new(
        event_loop: &ActiveEventLoop,
        window: &Arc<Window>,
        objects: &HashMap<ObjectId, GO>,
        camera: &Camera,
    ) -> Self {
        let (mut renderer, color_images) = Self::raw(event_loop, window);

        let gpu_camera = renderer.build_gpu_camera(camera, color_images.len());
        renderer.gpu_camera = Some(gpu_camera);
        renderer.update_gpu_objects(objects);
        renderer.create_frame_resources(color_images);
        renderer
    }

    pub fn aspect_ratio(&self) -> f32 {
        let extent = self.swapchain.image_extent();
        extent[0] as f32 / extent[1] as f32
    }

    pub fn descriptor_set_layout(&self, binding: usize) -> Arc<DescriptorSetLayout> {
        let pipeline_layout = self.pipeline.layout();
        pipeline_layout.set_layouts()[binding].clone()
    }
}
