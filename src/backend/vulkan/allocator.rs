use crate::{
    backend::vulkan::{VulkanBackend, gpu_object::GPUObject}, objects::{GO, ObjectId, camera::Camera, ubo::UBO},
};
use std::{collections::HashMap, sync::Arc};
use vulkano::{
    buffer::{Buffer, BufferContents, BufferCreateInfo, BufferUsage, Subbuffer},
    command_buffer::{
        AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer,
        RenderPassBeginInfo, SubpassBeginInfo, SubpassContents,
        allocator::StandardCommandBufferAllocator,
    },
    descriptor_set::{
        DescriptorSet, WriteDescriptorSet, allocator::StandardDescriptorSetAllocator,
        layout::DescriptorSetLayout,
    },
    memory::allocator::{AllocationCreateInfo, MemoryTypeFilter, StandardMemoryAllocator},
    pipeline::{Pipeline, PipelineBindPoint},
};

impl VulkanBackend {
    pub fn create_allocator(&mut self) -> Arc<StandardMemoryAllocator> {
        let device = self.device.as_ref().expect("No device");
        Arc::new(StandardMemoryAllocator::new_default(device.clone()))
    }

    pub fn get_gpu_buffer<T>(&self, data: &[T], usage: BufferUsage) -> Subbuffer<[T]>
    where
        T: BufferContents + Copy,
    {
        let allocator = self.mem_allocator.as_ref().expect("No allocator");
        let create_info = BufferCreateInfo {
            usage,
            ..Default::default()
        };
        let alloc_info = AllocationCreateInfo {
            memory_type_filter: MemoryTypeFilter::PREFER_DEVICE
                | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
            ..Default::default()
        };
        Buffer::from_iter(
            allocator.clone(),
            create_info,
            alloc_info,
            data.iter().copied(),
        )
        .unwrap()
    }

    pub fn get_uniform_buffer(&self, object: &GO, camera: &Camera) -> Subbuffer<[UBO]> {
        let extent = self.renderer.as_ref().unwrap().swapchain.image_extent();
        let aspect_ratio = extent[0] as f32 / extent[1] as f32;
        let ubo = UBO::new(
            object.model_mat(),
            camera.view_mat(),
            camera.proj_mat(aspect_ratio),
        );
        self.get_gpu_buffer(&[ubo], BufferUsage::UNIFORM_BUFFER)
    }

    pub fn create_command_buffer_allocator(&self) -> Arc<StandardCommandBufferAllocator> {
        Arc::new(StandardCommandBufferAllocator::new(
            self.device.as_ref().unwrap().clone(),
            Default::default(),
        ))
    }

    pub fn get_command_buffer_builder(
        &self,
        usage: CommandBufferUsage,
    ) -> AutoCommandBufferBuilder<PrimaryAutoCommandBuffer> {
        AutoCommandBufferBuilder::primary(
            self.cbuffer_allocator.as_ref().unwrap().clone(),
            self.queue.as_ref().unwrap().queue_family_index(),
            usage,
        )
        .unwrap()
    }

    pub fn create_descriptor_set_allocator(&self) -> Arc<StandardDescriptorSetAllocator> {
        Arc::new(StandardDescriptorSetAllocator::new(
            self.device.as_ref().unwrap().clone(),
            Default::default(),
        ))
    }

    pub fn get_descriptor_set(
        &self,
        layout: Arc<DescriptorSetLayout>,
        buffer: Subbuffer<[UBO]>,
    ) -> Arc<DescriptorSet> {
        DescriptorSet::new(
            self.descr_set_allocator.as_ref().unwrap().clone(),
            layout,
            [WriteDescriptorSet::buffer(0, buffer)],
            [],
        )
        .unwrap()
    }

    pub fn build_command_buffers(&mut self) -> Vec<Arc<PrimaryAutoCommandBuffer>> {
        let mut command_buffers: Vec<Arc<PrimaryAutoCommandBuffer>> = Vec::new();
        let renderer = self.renderer.as_ref().unwrap();
        let pipeline_layout = renderer.pipeline.layout();
        unsafe {
            for fb in renderer.framebuffers.iter() {
                let mut builder =
                    self.get_command_buffer_builder(CommandBufferUsage::MultipleSubmit);

                builder
                    .begin_render_pass(
                        RenderPassBeginInfo {
                            clear_values: vec![Some([0.0, 0.0, 0.0, 0.0].into()), Some(1.0.into())],
                            ..RenderPassBeginInfo::framebuffer(fb.clone())
                        },
                        SubpassBeginInfo {
                            contents: SubpassContents::Inline,
                            ..Default::default()
                        },
                    )
                    .unwrap()
                    .bind_pipeline_graphics(renderer.pipeline.clone())
                    .unwrap();

                for object in self.gpu_objects.values() {
                    builder.bind_vertex_buffers(0, object.mesh.vertices.clone()).unwrap();
                    builder
                        .bind_descriptor_sets(
                            PipelineBindPoint::Graphics,
                            pipeline_layout.clone(),
                            0,
                            object.descriptor_set.clone(),
                        )
                        .unwrap();
                    if let Some(indices) = object.mesh.indices.as_ref() {
                        builder.bind_index_buffer(indices.clone()).unwrap();
                        builder
                            .draw_indexed(indices.len() as u32, 1, 0, 0, 0)
                            .unwrap();
                    } else {
                        builder.draw(object.mesh.vertices.len() as u32, 1, 0, 0).unwrap();
                    };
                }

                builder.end_render_pass(Default::default()).unwrap();
                command_buffers.push(builder.build().unwrap());
            }
        }
        command_buffers
    }

    pub fn set_buffers(&mut self, objects: &HashMap<ObjectId, GO>, camera: &Camera) {
        let (c_buffers, u_buffers) = self.get_objects_buffers(objects, camera);
        self.command_buffers = c_buffers;
        self.uniform_buffers = u_buffers;
        self.alloc_object_count = objects.len();
    }

    pub fn update_uniform_buffers(&self, camera: &Camera) {
        let extent = self.renderer.as_ref().unwrap().swapchain.image_extent();
        let aspect_ratio = extent[0] as f32 / extent[1] as f32;

        for object in self.gpu_objects.values() {
            let ubo = UBO::new(
                object.model_mat(),
                camera.view_mat(),
                camera.proj_mat(aspect_ratio),
            );

            let mut buffer = object.uniform_buffer.write().unwrap();
            buffer[0] = ubo;
        }
    }
}
