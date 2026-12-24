use std::sync::Arc;

use vulkano::{
    buffer::{Buffer, BufferContents, BufferCreateInfo, BufferUsage, Subbuffer},
    command_buffer::{
        AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer,
        allocator::StandardCommandBufferAllocator,
    },
    descriptor_set::{
        DescriptorSet, WriteDescriptorSet, allocator::StandardDescriptorSetAllocator,
        layout::DescriptorSetLayout,
    },
    device::Device,
    format::Format,
    image::{Image, ImageCreateInfo, ImageType, ImageUsage},
    memory::allocator::{AllocationCreateInfo, MemoryTypeFilter, StandardMemoryAllocator},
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

    pub fn allocate_buffer<T>(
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

    pub fn allocate_image(&self, extent: [u32; 3], usage: ImageUsage, format: Format) {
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
        .unwrap();
    }

    pub fn allocate_command_buffer_builder(
        &self,
        queue_family_index: u32,
        usage: CommandBufferUsage,
    ) -> AutoCommandBufferBuilder<PrimaryAutoCommandBuffer> {
        AutoCommandBufferBuilder::primary(self.cb_alloc.clone(), queue_family_index, usage).unwrap()
    }
}
