use std::sync::Arc;

use vulkano::buffer::{BufferUsage, Subbuffer};
use vulkano::descriptor_set::DescriptorSet;
use vulkano::pipeline::Pipeline;

use crate::backend::vulkan::VulkanBackend;
use crate::objects::ubo::UBO;
use crate::objects::GO;
use crate::objects::camera::Camera;
use crate::objects::mesh::{Mesh, V};

pub struct GPUMesh {
    pub vertices: Subbuffer<[V]>,
    pub indices: Option<Subbuffer<[u32]>>,
}

impl VulkanBackend {
    pub fn build_gpu_mesh(&self, mesh: Arc<Mesh>) -> GPUMesh {
        let vertices = self.get_gpu_buffer(&mesh.vertices, BufferUsage::VERTEX_BUFFER);
        let indices = match mesh.indices.as_ref() {
            Some(indices) => Some(self.get_gpu_buffer(&indices, BufferUsage::INDEX_BUFFER)),
            None => None,
        };
        GPUMesh {
            vertices,
            indices,
        }
    }

    pub fn build_gpu_object(&self, object: GO, camera: &Camera) -> GPUObject {
        let renderer = self.renderer.as_ref().unwrap();
        let pipeline_layout = renderer.pipeline.layout();
        let set_layout = pipeline_layout.set_layouts()[0].clone();

        let uniform_buffer = self.get_uniform_buffer(&object, camera);
        let descriptor_set = self.get_descriptor_set(set_layout, uniform_buffer.clone());
        let mesh = self.build_gpu_mesh(object.mesh);
        GPUObject::new(mesh, uniform_buffer, descriptor_set, object.revision)
    }
}


pub struct GPUObject {
    pub mesh: Arc<GPUMesh>,
    pub uniform_buffer: Arc<Subbuffer<[UBO]>>,
    pub descriptor_set: Arc<DescriptorSet>,
    pub revision: Option<u64>,
}


impl GPUObject {
    pub fn new(mesh: GPUMesh, uniform_buffer: Subbuffer<[UBO]>, descriptor_set: Arc<DescriptorSet>, revision: Option<u64>) -> Self {
        Self {
            mesh: Arc::new(mesh), uniform_buffer: Arc::new(uniform_buffer), descriptor_set, revision,
        }
    }
}
