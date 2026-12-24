use crate::rendering::vulkan::allocator::VulkanAllocator;
use vulkano::{
    buffer::{Buffer, BufferContents, BufferCreateInfo, BufferUsage, Subbuffer},
    memory::allocator::{AllocationCreateInfo, MemoryTypeFilter},
};

impl VulkanAllocator {
    pub fn allocate_gpu_buffer<T>(
        &self,
        data: &[T],
        usage: BufferUsage,
        type_filter: MemoryTypeFilter,
    ) -> Subbuffer<[T]>
    where
        T: BufferContents + Copy,
    {
        let create_info = BufferCreateInfo {
            usage,
            ..Default::default()
        };
        let alloc_info = AllocationCreateInfo {
            memory_type_filter: type_filter,
            ..Default::default()
        };
        Buffer::from_iter(
            self.mem_alloc.clone(),
            create_info,
            alloc_info,
            data.iter().copied(),
        )
        .unwrap()
    }
}
