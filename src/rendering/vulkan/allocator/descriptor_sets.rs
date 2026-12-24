use std::sync::Arc;

use vulkano::{
    buffer::Subbuffer,
    descriptor_set::{DescriptorSet, WriteDescriptorSet, layout::DescriptorSetLayout},
};

use crate::rendering::vulkan::allocator::VulkanAllocator;

impl VulkanAllocator {
    pub fn allocate_descriptor_set<T>(
        &self,
        layout: Arc<DescriptorSetLayout>,
        buffer: Subbuffer<[T]>,
    ) -> Arc<DescriptorSet> {
        DescriptorSet::new(
            self.ds_alloc.clone(),
            layout,
            [WriteDescriptorSet::buffer(0, buffer)],
            [],
        )
        .unwrap()
    }
}
