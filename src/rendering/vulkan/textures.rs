use std::{fs, sync::Arc};

use vulkano::{
    buffer::BufferUsage,
    format::Format,
    image::{Image, ImageUsage, sampler::Sampler, view::ImageView},
    memory::allocator::MemoryTypeFilter,
};

use crate::rendering::vulkan::VulkanRender;

pub struct GPUTextureArray {
    pub image: Arc<Image>,
    pub view: Arc<ImageView>,
    pub sampler: Arc<Sampler>,
}

impl VulkanRender {
    pub fn load_texture_array(&self, dir_path: String, height: u32, width: u32) {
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

        let texture_image = self.allocator.allocate_image(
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
            texture_image,
            image_extent,
            layer_size,
            textures.len(),
        );
    }
}
