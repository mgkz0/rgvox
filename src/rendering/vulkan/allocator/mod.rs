pub mod command_buffers;
pub mod descriptor_sets;
pub mod gpu_buffers;
pub mod images;

use std::sync::Arc;

use vulkano::{
    command_buffer::allocator::StandardCommandBufferAllocator,
    descriptor_set::allocator::StandardDescriptorSetAllocator, device::Device,
    memory::allocator::StandardMemoryAllocator,
};

pub struct VulkanAllocator {
    mem_alloc: Arc<StandardMemoryAllocator>,
    ds_alloc: Arc<StandardDescriptorSetAllocator>,
    cb_alloc: Arc<StandardCommandBufferAllocator>,
}

impl VulkanAllocator {
    pub fn new(device: Arc<Device>) -> VulkanAllocator {
        let mem_alloc = Arc::new(StandardMemoryAllocator::new_default(device.clone()));
        let cb_alloc = Arc::new(StandardCommandBufferAllocator::new(
            device.clone(),
            Default::default(),
        ));
        let ds_alloc = Arc::new(StandardDescriptorSetAllocator::new(
            device.clone(),
            Default::default(),
        ));
        Self {
            mem_alloc,
            ds_alloc,
            cb_alloc,
        }
    }
}
