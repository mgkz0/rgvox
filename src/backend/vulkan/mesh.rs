use std::sync::Arc;

use crate::backend::vulkan::VulkanBackend;
use crate::objects::mesh::{Mesh, V};
use vulkano::buffer::{BufferUsage, Subbuffer};

impl VulkanBackend {
    pub fn get_mesh_buffers(&self, mesh: Arc<Mesh>) -> (Subbuffer<[V]>, Option<Subbuffer<[u32]>>) {
        let vertex_buffer = self.get_gpu_buffer(&mesh.vertices, BufferUsage::VERTEX_BUFFER);
        let index_buffer = match mesh.indices.as_ref() {
            Some(indices) => Some(self.get_gpu_buffer(&indices, BufferUsage::INDEX_BUFFER)),
            None => None,
        };

        (vertex_buffer, index_buffer)
    }
}
