use std::sync::Arc;

use vulkano::{
    image::Image,
    render_pass::Framebuffer,
    sync::{GpuFuture, future::FenceSignalFuture},
};

type FrameFence = FenceSignalFuture<Box<dyn GpuFuture>>;

pub struct FrameResource {
    pub framebuffer: Arc<Framebuffer>,
    pub color_image: Arc<Image>,
    pub depth_image: Arc<Image>,
    pub fence: Option<Arc<FrameFence>>,
}

impl FrameResource {
    pub fn new(
        framebuffer: Arc<Framebuffer>,
        color_image: Arc<Image>,
        depth_image: Arc<Image>,
    ) -> Self {
        Self {
            framebuffer,
            color_image,
            depth_image,
            fence: None,
        }
    }
}
