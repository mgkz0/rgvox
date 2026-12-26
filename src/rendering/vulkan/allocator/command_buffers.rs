use vulkano::command_buffer::{
    AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer,
};

use crate::rendering::vulkan::allocator::VulkanAllocator;

impl VulkanAllocator {
    pub fn allocate_command_buffer_builder(
        &self,
        queue_family_index: u32,
        usage: CommandBufferUsage,
    ) -> AutoCommandBufferBuilder<PrimaryAutoCommandBuffer> {
        AutoCommandBufferBuilder::primary(self.cb_alloc.clone(), queue_family_index, usage).unwrap()
    }
}
