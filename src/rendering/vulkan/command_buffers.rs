use std::sync::Arc;

use vulkano::{
    buffer::Subbuffer,
    command_buffer::{
        BufferImageCopy, CommandBufferUsage, CopyBufferToImageInfo, PrimaryAutoCommandBuffer,
        RenderPassBeginInfo, SubpassBeginInfo, SubpassContents,
    },
    image::{Image, ImageAspects, ImageSubresourceLayers},
    pipeline::{Pipeline, PipelineBindPoint},
    render_pass::Framebuffer,
};

use crate::rendering::vulkan::VulkanRender;

impl VulkanRender {
    pub fn build_render_command_buffer(
        &self,
        frame_resource_idx: usize,
        framebuffer: Arc<Framebuffer>,
    ) -> Arc<PrimaryAutoCommandBuffer> {
        let pipeline_layout = self.pipeline.layout();
        unsafe {
            let mut builder = self.allocator.allocate_command_buffer_builder(
                self.queue.queue_family_index(),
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
                .bind_pipeline_graphics(self.pipeline.clone())
                .unwrap();

            for object in self.gpu_objects.values() {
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
                            self.gpu_camera.as_ref().unwrap().descriptor_sets[frame_resource_idx]
                                .clone(),
                            self.texture_array.as_ref().unwrap().descriptor_set.clone(),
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

    pub fn build_texture_upload_command_buffer(
        &self,
        staging_buffer: Subbuffer<[u8]>,
        texture_image: Arc<Image>,
        image_extent: [u32; 3],
        layer_size: u64,
        layers_count: usize,
    ) -> Arc<PrimaryAutoCommandBuffer> {
        let mut builder = self.allocator.allocate_command_buffer_builder(
            self.queue.queue_family_index(),
            CommandBufferUsage::OneTimeSubmit,
        );

        let mut copy_info =
            CopyBufferToImageInfo::buffer_image(staging_buffer, texture_image.clone());

        copy_info.regions.clear();

        for i in 0..layers_count {
            copy_info.regions.push(BufferImageCopy {
                buffer_offset: i as u64 * layer_size,
                image_subresource: ImageSubresourceLayers {
                    aspects: ImageAspects::COLOR,
                    mip_level: 0,
                    array_layers: i as u32..i as u32 + 1,
                },
                image_extent,
                ..Default::default()
            });
        }

        builder.copy_buffer_to_image(copy_info).unwrap();
        builder.build().unwrap()
    }
}
