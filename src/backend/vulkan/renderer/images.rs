use std::sync::Arc;

use vulkano::{
    format::Format,
    image::{Image, ImageCreateInfo, ImageType, ImageUsage},
    memory::allocator::{AllocationCreateInfo, StandardMemoryAllocator},
};

use crate::backend::vulkan::renderer::VulkanRenderer;

impl VulkanRenderer {
    pub fn create_image(
        &self,
        alloc: Arc<StandardMemoryAllocator>,
        extent: [u32; 3],
        usage: ImageUsage,
        format: Format,
    ) {
        Image::new(
            alloc.clone(),
            ImageCreateInfo {
                image_type: ImageType::Dim2d,
                format,
                extent,
                usage,
                ..Default::default()
            },
            AllocationCreateInfo::default(),
        )
        .unwrap();
    }
}
