use std::sync::Arc;

use vulkano::descriptor_set::{DescriptorSet, WriteDescriptorSet, layout::DescriptorSetLayout};

use crate::rendering::vulkan::allocator::VulkanAllocator;

impl VulkanAllocator {
    pub fn allocate_descriptor_set(
        &self,
        layout: Arc<DescriptorSetLayout>,
        data: WriteDescriptorSet,
    ) -> Arc<DescriptorSet> {
        DescriptorSet::new(self.ds_alloc.clone(), layout, [data], []).unwrap()
    }
}
