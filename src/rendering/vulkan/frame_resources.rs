use std::sync::Arc;

use vulkano::command_buffer::PrimaryAutoCommandBuffer;
use vulkano::image::ImageUsage;
use vulkano::{
    format::Format,
    image::{Image, view::ImageView},
    render_pass::{Framebuffer, FramebufferCreateInfo, RenderPass},
    sync::{GpuFuture, future::FenceSignalFuture},
};

use crate::rendering::vulkan::VulkanRender;

type FrameFence = FenceSignalFuture<Box<dyn GpuFuture>>;

pub struct FrameResource {
    pub framebuffer: Arc<Framebuffer>,
    pub color_image: Arc<Image>,
    pub depth_image: Arc<Image>,
    pub fence: Option<Arc<FrameFence>>,
    pub command_buffer: Arc<PrimaryAutoCommandBuffer>,
}

impl FrameResource {
    pub fn new(
        framebuffer: Arc<Framebuffer>,
        color_image: Arc<Image>,
        depth_image: Arc<Image>,
        command_buffer: Arc<PrimaryAutoCommandBuffer>,
    ) -> Self {
        Self {
            framebuffer,
            color_image,
            depth_image,
            fence: None,
            command_buffer,
        }
    }
}

impl VulkanRender {
    pub fn create_framebuffer(
        render_pass: Arc<RenderPass>,
        color_image: Arc<Image>,
        depth_image: Arc<Image>,
    ) -> Arc<Framebuffer> {
        let c_view = ImageView::new_default(color_image.clone()).unwrap();
        let d_view = ImageView::new_default(depth_image.clone()).unwrap();

        Framebuffer::new(
            render_pass.clone(),
            FramebufferCreateInfo {
                attachments: vec![c_view, d_view],
                ..Default::default()
            },
        )
        .unwrap()
    }

    pub fn build_frame_resource(
        &self,
        color_image: Arc<Image>,
        resource_idx: usize,
    ) -> FrameResource {
        let depth_image = self.allocator.allocate_image(
            color_image.extent(),
            ImageUsage::DEPTH_STENCIL_ATTACHMENT,
            Format::D16_UNORM,
        );

        let framebuffer = Self::create_framebuffer(
            self.render_pass.clone(),
            color_image.clone(),
            depth_image.clone(),
        );
        let command_buffer = self.allocator.allocate_command_buffer(
            self.queue.queue_family_index(),
            resource_idx,
            framebuffer.clone(),
            self.pipeline.clone(),
            &self.gpu_objects,
            self.gpu_camera.as_ref().unwrap(),
        );

        FrameResource::new(framebuffer, color_image, depth_image, command_buffer)
    }

    pub fn create_frame_resources(&mut self, color_images: Vec<Arc<Image>>) -> Vec<FrameResource> {
        let mut resources = Vec::new();
        for (resource_idx, color_image) in color_images.iter().enumerate() {
            let resource = self.build_frame_resource(color_image.clone(), resource_idx);
            resources.push(resource)
        }
        resources
    }

    pub fn recreate_resources_command_buffers(&mut self) {
        for (resource_idx, resource) in self.frame_resources.iter_mut().enumerate() {
            resource.command_buffer = self.allocator.allocate_command_buffer(
                self.queue.queue_family_index(),
                resource_idx,
                resource.framebuffer.clone(),
                self.pipeline.clone(),
                &self.gpu_objects,
                self.gpu_camera.as_ref().unwrap(),
            );
        }
    }
}
