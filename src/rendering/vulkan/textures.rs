use std::{fs, sync::Arc};

use vulkano::{
    buffer::BufferUsage,
    descriptor_set::{DescriptorSet, WriteDescriptorSet},
    format::Format,
    image::{
        Image, ImageAspects, ImageSubresourceRange, ImageUsage,
        sampler::{Sampler, SamplerAddressMode, SamplerCreateInfo},
        view::{ImageView, ImageViewCreateInfo, ImageViewType},
    },
    memory::allocator::MemoryTypeFilter,
    sync::{self, GpuFuture},
};

use crate::rendering::vulkan::VulkanRender;

pub struct GPUTextureArray {
    pub image: Arc<Image>,
    pub view: Arc<ImageView>,
    pub sampler: Arc<Sampler>,
    pub descriptor_set: Arc<DescriptorSet>,
}

impl VulkanRender {
    pub fn load_texture_array(&self, dir_path: String, height: u32, width: u32) -> GPUTextureArray {
        let mut textures_pixels = Vec::new();
        let mut textures = Vec::new();
        for entry in fs::read_dir(&dir_path).unwrap() {
            let texture = entry.unwrap().file_name();
            let image = image::open(dir_path.to_string() + texture.to_str().unwrap())
                .expect("failed to load texture image")
                .to_rgba8();
            textures.push(texture);
            let pixels = image.into_raw();
            textures_pixels.extend_from_slice(&pixels);
        }

        let image_extent = [width, height, 1];
        let layer_size = (width * height * 4) as u64;

        let image = self.allocator.allocate_image(
            [width, height, 1],
            ImageUsage::TRANSFER_DST | ImageUsage::SAMPLED,
            Format::R8G8B8A8_UNORM,
            textures.len() as u32,
        );

        let staging_buffer = self.allocator.allocate_gpu_buffer(
            &textures_pixels,
            BufferUsage::TRANSFER_SRC,
            MemoryTypeFilter::PREFER_HOST,
        );

        let command_buffer = self.build_texture_upload_command_buffer(
            staging_buffer,
            image.clone(),
            image_extent,
            layer_size,
            textures.len(),
        );

        let future = sync::now(self.device.clone())
            .then_execute(self.queue.clone(), command_buffer)
            .unwrap()
            .then_signal_fence_and_flush()
            .unwrap();

        future.wait(None).unwrap();

        let view = ImageView::new(
            image.clone(),
            ImageViewCreateInfo {
                view_type: ImageViewType::Dim2dArray,
                format: Format::R8G8B8A8_UNORM,
                subresource_range: ImageSubresourceRange {
                    aspects: ImageAspects::COLOR,
                    mip_levels: 0..1,
                    array_layers: 0..textures.len() as u32,
                },
                ..Default::default()
            },
        )
        .unwrap();
        let sampler = Sampler::new(
            self.device.clone(),
            SamplerCreateInfo {
                address_mode: [
                    SamplerAddressMode::Repeat,
                    SamplerAddressMode::Repeat,
                    SamplerAddressMode::Repeat,
                ],
                ..Default::default()
            },
        )
        .unwrap();
        let descriptor_set = self.allocator.allocate_descriptor_set(
            self.descriptor_set_layout(2),
            WriteDescriptorSet::image_view_sampler(0, view.clone(), sampler.clone()),
        );

        GPUTextureArray {
            image,
            view,
            sampler,
            descriptor_set,
        }
    }
}
