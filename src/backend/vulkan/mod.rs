pub mod allocator;
pub mod device;
pub mod gpu_object;
pub mod instance;
pub mod renderer;
pub mod shaders;
pub mod surface;

use crate::backend::GraphicsError;
use crate::backend::vulkan::gpu_object::{GPUCamera, GPUObject};
use crate::backend::vulkan::renderer::VulkanRenderer;
use crate::objects::camera::Camera;
use crate::objects::ubo::CameraUBO;
use crate::objects::{GO, ObjectId};
use std::collections::HashMap;
use std::sync::Arc;
use vulkano::buffer::Subbuffer;
use vulkano::command_buffer::PrimaryAutoCommandBuffer;
use vulkano::command_buffer::allocator::StandardCommandBufferAllocator;
use vulkano::descriptor_set::allocator::StandardDescriptorSetAllocator;
use vulkano::memory::allocator::StandardMemoryAllocator;
use vulkano::swapchain::SwapchainPresentInfo;
use vulkano::sync::GpuFuture;
use vulkano::sync::future::FenceSignalFuture;
use vulkano::{Validated, VulkanError, swapchain, sync};
use vulkano::{
    device::{Device, Queue},
    instance::Instance,
    swapchain::Surface,
};
use winit::dpi::PhysicalSize;
use winit::event_loop::EventLoop;
use winit::window::Window;

type FrameFence = FenceSignalFuture<Box<dyn GpuFuture>>;

pub struct VulkanBackend {
    instance: Arc<Instance>,
    device: Option<Arc<Device>>,
    surface: Option<Arc<Surface>>,
    queue: Option<Arc<Queue>>,
    renderer: Option<VulkanRenderer>,
    mem_allocator: Option<Arc<StandardMemoryAllocator>>,
    cbuffer_allocator: Option<Arc<StandardCommandBufferAllocator>>,
    command_buffers: Vec<Arc<PrimaryAutoCommandBuffer>>,
    fences: Vec<Option<Arc<FrameFence>>>,
    prev_fence_idx: usize,
    descr_set_allocator: Option<Arc<StandardDescriptorSetAllocator>>,
    gpu_objects: HashMap<ObjectId, GPUObject>,
    gpu_camera: Option<GPUCamera>,
}

impl VulkanBackend {
    pub fn new(event_loop: &EventLoop<()>) -> Result<Self, GraphicsError> {
        let instance = Self::init_instance(event_loop)?;
        Ok(Self {
            instance,
            device: None,
            surface: None,
            queue: None,
            renderer: None,
            mem_allocator: None,
            cbuffer_allocator: None,
            descr_set_allocator: None,
            command_buffers: Vec::new(),
            fences: Vec::new(),
            prev_fence_idx: 0,
            gpu_objects: HashMap::new(),
            gpu_camera: None,
        })
    }

    pub fn init_from_runtime(
        &mut self,
        window: &Arc<Window>,
        objects: &HashMap<ObjectId, GO>,
        camera: &Camera,
    ) -> Result<(), GraphicsError> {
        //TODO add error handling for potential panics
        let surface = self.create_surface(window)?;
        self.surface = Some(surface.clone());
        let (device, queue) = self.create_device_with_queue()?;
        self.device = Some(device.clone());
        self.queue = Some(queue);
        let mem_allocator = self.create_allocator();
        let cbuffer_allocator = self.create_command_buffer_allocator();
        self.mem_allocator = Some(mem_allocator.clone());
        self.cbuffer_allocator = Some(cbuffer_allocator.clone());
        self.descr_set_allocator = Some(self.create_descriptor_set_allocator());

        self.renderer = Some(VulkanRenderer::new(
            window.inner_size(),
            surface,
            device,
            mem_allocator,
        ));
        self.fences = vec![None; self.renderer.as_ref().unwrap().color_images.len()];
        self.update_gpu_objects(objects);
        self.gpu_camera = Some(self.build_gpu_camera(camera));
        self.command_buffers = self.get_command_buffers();
        Ok(())
    }

    pub fn resize(
        &mut self,
        size: PhysicalSize<u32>,
        objects: &HashMap<ObjectId, GO>,
        camera: &Camera,
    ) {
        self.renderer.as_mut().unwrap().recreate(
            size,
            self.surface.as_ref().unwrap().clone(),
            self.device.as_ref().unwrap().clone(),
            self.mem_allocator.as_ref().unwrap().clone(),
        );
        self.fences = vec![None; self.renderer.as_ref().unwrap().color_images.len()];
        self.prev_fence_idx = 0;
        let gpu_camera = self.gpu_camera.as_ref().unwrap();
        if gpu_camera.uniform_buffers.len() != self.image_count() {
            self.gpu_camera = Some(self.build_gpu_camera(camera));
        } else {
            for i in 0..self.image_count() {
                self.update_gpu_camera_ubo(camera, i);
            }
        }
        self.update_gpu_objects(objects);
        self.command_buffers = self.get_command_buffers();
    }

    pub fn draw(
        &mut self,
        objects: &HashMap<ObjectId, GO>,
        camera: &Camera,
        size: PhysicalSize<u32>,
    ) {
        if self.update_gpu_objects(objects) {
            self.command_buffers = self.get_command_buffers();
        }

        let (image_idx, suboptimal, acquire_future) = match swapchain::acquire_next_image(
            self.renderer.as_ref().unwrap().swapchain.clone(),
            None,
        )
        .map_err(Validated::unwrap)
        {
            Ok(r) => r,
            Err(VulkanError::OutOfDate) => {
                self.resize(size, objects, camera);
                return;
            }
            Err(e) => panic!("failed to acquire next image: {e}"),
        };
        if suboptimal {
            self.resize(size, objects, camera);
            return;
        }

        if let Some(image_fence) = &self.fences[image_idx as usize] {
            image_fence.wait(None).unwrap();
        }

        self.update_gpu_camera_ubo(camera, image_idx as usize);

        let previous_future = match self.fences[self.prev_fence_idx].clone() {
            // Create a NowFuture
            None => {
                let mut now = sync::now(self.device.as_ref().unwrap().clone());
                now.cleanup_finished();

                now.boxed()
            }
            // Use the existing FenceSignalFuture
            Some(fence) => fence.boxed(),
        };

        let queue = self.queue.as_ref().unwrap();
        let future = previous_future
            .join(acquire_future)
            .then_execute(
                queue.clone(),
                self.command_buffers[image_idx as usize].clone(),
            )
            .unwrap()
            .then_swapchain_present(
                queue.clone(),
                SwapchainPresentInfo::swapchain_image_index(
                    self.renderer.as_ref().unwrap().swapchain.clone(),
                    image_idx,
                ),
            )
            .boxed()
            .then_signal_fence_and_flush();

        self.fences[image_idx as usize] = match future.map_err(Validated::unwrap) {
            Ok(value) => {
                self.prev_fence_idx = image_idx as usize;
                Some(Arc::new(value))
            }
            Err(VulkanError::OutOfDate) => {
                self.resize(size, objects, camera);
                return;
            }
            Err(e) => {
                println!("failed to flush future: {e}");
                None
            }
        };
    }
}
