use image::GenericImageView;
use vulkano::{buffer::BufferUsage, memory::allocator::MemoryTypeFilter};

use crate::rendering::vulkan::VulkanRender;

impl VulkanRender {
    // TODO - add texture loading
    pub fn load_texture_image(&self, name: String) {
        let path = String::from("textures/") + &name;
        let img = image::open(path)
            .expect("failed to load texture image")
            .to_rgba8();

        let (tex_width, tex_height) = img.dimensions();
        let image_size = (tex_width * tex_height * 4) as usize;
        let pixels = img.into_raw();

        let staging_buffer = self.allocator.allocate_gpu_buffer(
            &pixels,
            BufferUsage::TRANSFER_SRC,
            MemoryTypeFilter::PREFER_HOST,
        );
    }
}
