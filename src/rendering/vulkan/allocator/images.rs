use std::sync::Arc;

use vulkano::{
    format::Format,
    image::{Image, ImageCreateInfo, ImageType, ImageUsage},
    memory::allocator::AllocationCreateInfo,
};

use crate::rendering::vulkan::allocator::VulkanAllocator;

impl VulkanAllocator {
    pub fn allocate_image(
        &self,
        extent: [u32; 3],
        usage: ImageUsage,
        format: Format,
    ) -> Arc<Image> {
        Image::new(
            self.mem_alloc.clone(),
            ImageCreateInfo {
                image_type: ImageType::Dim2d,
                format,
                extent,
                usage,
                ..Default::default()
            },
            AllocationCreateInfo::default(),
        )
        .unwrap()
    }
}
