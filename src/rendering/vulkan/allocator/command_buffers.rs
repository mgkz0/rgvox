use std::{collections::HashMap, sync::Arc};

use vulkano::{
    command_buffer::{
        AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer,
        RenderPassBeginInfo, SubpassBeginInfo, SubpassContents,
    },
    pipeline::{GraphicsPipeline, Pipeline, PipelineBindPoint},
    render_pass::Framebuffer,
};

use crate::{
    objects::ObjectId,
    rendering::vulkan::{
        allocator::VulkanAllocator,
        gpu_objects::{GPUCamera, GPUObject},
    },
};

impl VulkanAllocator {
    pub fn allocate_command_buffer_builder(
        &self,
        queue_family_index: u32,
        usage: CommandBufferUsage,
    ) -> AutoCommandBufferBuilder<PrimaryAutoCommandBuffer> {
        AutoCommandBufferBuilder::primary(self.cb_alloc.clone(), queue_family_index, usage).unwrap()
    }

    pub fn allocate_command_buffer(
        &self,
        queue_family_idx: u32,
        resource_idx: usize,
        framebuffer: Arc<Framebuffer>,
        pipeline: Arc<GraphicsPipeline>,
        objects: &HashMap<ObjectId, GPUObject>,
        camera: &GPUCamera,
    ) -> Arc<PrimaryAutoCommandBuffer> {
        let pipeline_layout = pipeline.layout();
        unsafe {
            let mut builder = self.allocate_command_buffer_builder(
                queue_family_idx,
                CommandBufferUsage::MultipleSubmit,
            );
            builder
                .begin_render_pass(
                    RenderPassBeginInfo {
                        clear_values: vec![Some([0.0, 0.0, 0.0, 0.0].into()), Some(1.0.into())],
                        ..RenderPassBeginInfo::framebuffer(framebuffer.clone())
                    },
                    SubpassBeginInfo {
                        contents: SubpassContents::Inline,
                        ..Default::default()
                    },
                )
                .unwrap()
                .bind_pipeline_graphics(pipeline.clone())
                .unwrap();

            for object in objects.values() {
                builder
                    .bind_vertex_buffers(0, object.mesh.vertices.clone())
                    .unwrap();
                builder
                    .bind_descriptor_sets(
                        PipelineBindPoint::Graphics,
                        pipeline_layout.clone(),
                        0,
                        (
                            object.descriptor_set.clone(),
                            camera.descriptor_sets[resource_idx].clone(),
                        ),
                    )
                    .unwrap();
                if let Some(indices) = object.mesh.indices.as_ref() {
                    builder.bind_index_buffer(indices.clone()).unwrap();
                    builder
                        .draw_indexed(indices.len() as u32, 1, 0, 0, 0)
                        .unwrap();
                } else {
                    builder
                        .draw(object.mesh.vertices.len() as u32, 1, 0, 0)
                        .unwrap();
                };
            }

            builder.end_render_pass(Default::default()).unwrap();
            builder.build().unwrap()
        }
    }
}
