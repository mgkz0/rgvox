pub mod allocator;
pub mod command_buffers;
mod devices;
pub mod draw_api;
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
    pipeline::{GraphicsPipeline, Pipeline, graphics::viewport::Viewport},
    render_pass::RenderPass,
    swapchain::{Surface, Swapchain},
};
use winit::{dpi::PhysicalSize, event_loop::ActiveEventLoop, window::Window};

use crate::{
    objects::{GO, ObjectId, camera::Camera},
    rendering::vulkan::{
        allocator::VulkanAllocator,
        frame_resources::FrameResource,
        gpu_objects::{GPUCamera, GPUObject},
        textures::GPUTextureArray,
    },
};

pub struct VulkanRender {
    surface: Arc<Surface>,
    device: Arc<Device>,
    queue: Arc<Queue>,
    allocator: VulkanAllocator,
    frame_resources: Vec<FrameResource>,
    swapchain: Arc<Swapchain>,
    render_pass: Arc<RenderPass>,
    viewport: Viewport,
    pipeline: Arc<GraphicsPipeline>,
    gpu_objects: HashMap<ObjectId, GPUObject>,
    gpu_camera: Option<GPUCamera>,
    prev_fence_idx: usize,
    texture_array: Option<GPUTextureArray>,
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
            prev_fence_idx: 0,
            texture_array: None,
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

        renderer.texture_array = Some(renderer.load_texture_array("/textures/".into(), 256, 256));
        let gpu_camera = renderer.build_gpu_camera(camera, color_images.len());
        renderer.gpu_camera = Some(gpu_camera);
        renderer.update_gpu_objects(objects);
        renderer.frame_resources = renderer.create_frame_resources(color_images);
        renderer
    }
    /// recreate main rendering parts & return new swapchain color images
    pub fn recreate(&mut self, size: PhysicalSize<u32>) -> Vec<Arc<Image>> {
        let (swapchain, color_images) = self.recreate_swapchain(size);
        self.swapchain = swapchain;
        self.render_pass = Self::create_render_pass(self.device.clone(), self.swapchain.clone());
        self.viewport.extent = size.into();
        self.pipeline = Self::create_pipeline(
            self.device.clone(),
            self.render_pass.clone(),
            self.viewport.clone(),
        );
        self.prev_fence_idx = 0;
        color_images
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
