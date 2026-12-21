use vulkano::buffer::{BufferUsage, Subbuffer};

use crate::backend::vulkan::VulkanBackend;
use crate::objects::GO;
use crate::objects::mesh::V;

pub struct GPUMesh {
    pub vertices: Subbuffer<[V]>,
    pub indices: Option<Subbuffer<[u32]>>,
    pub revision: Option<u64>,
}

impl VulkanBackend {
    pub fn build_gpu_mesh(&self, object: GO) -> GPUMesh {
        let vertices = self.get_gpu_buffer(&object.mesh.vertices, BufferUsage::VERTEX_BUFFER);
        let indices = match object.mesh.indices.as_ref() {
            Some(indices) => Some(self.get_gpu_buffer(&indices, BufferUsage::INDEX_BUFFER)),
            None => None,
        };
        GPUMesh {
            vertices,
            indices,
            revision: object.revision,
        }
    }
}
