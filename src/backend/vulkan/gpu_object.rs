use std::collections::HashMap;
use std::sync::Arc;

use vulkano::buffer::{BufferUsage, Subbuffer};
use vulkano::descriptor_set::DescriptorSet;
use vulkano::pipeline::Pipeline;

use crate::backend::vulkan::VulkanBackend;
use crate::objects::camera::Camera;
use crate::objects::mesh::{Mesh, V};
use crate::objects::ubo::UBO;
use crate::objects::{GO, ObjectId};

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
        GPUMesh { vertices, indices }
    }

    pub fn get_ubo(&self, object: &GO, camera: &Camera) -> UBO {
        let aspect_ratio = self.renderer.as_ref().unwrap().aspect_ratio();
        UBO::new(
            object.model_mat(),
            camera.view_mat(),
            camera.proj_mat(aspect_ratio),
        )
    }

    pub fn build_gpu_object(&self, object: &GO, camera: &Camera) -> GPUObject {
        let renderer = self.renderer.as_ref().unwrap();
        let pipeline_layout = renderer.pipeline.layout();
        let set_layout = pipeline_layout.set_layouts()[0].clone();

        let ubo = self.get_ubo(object, camera);
        let uniform_buffer = self.get_gpu_buffer(&[ubo], BufferUsage::UNIFORM_BUFFER);
        let descriptor_set = self.get_descriptor_set(set_layout, uniform_buffer.clone());
        let mesh = self.build_gpu_mesh(object.mesh.clone());
        GPUObject::new(mesh, uniform_buffer, descriptor_set, object.revision)
    }

    fn update_gpu_object_mesh(&mut self, id: &ObjectId, cpu_object: &GO) {
        let mesh = Arc::new(self.build_gpu_mesh(cpu_object.mesh.clone()));
        let Some(gpu_object) = self.gpu_objects.get_mut(id) else {
            return;
        };
        gpu_object.revision = cpu_object.revision;
        gpu_object.mesh = mesh;
    }

    fn update_gpu_object_ubo(&mut self, id: &ObjectId, cpu_object: &GO, camera: &Camera) {
        let ubo = self.get_ubo(cpu_object, camera);
        let Some(gpu_object) = self.gpu_objects.get_mut(id) else {
            return;
        };
        let mut buffer = gpu_object.uniform_buffer.write().unwrap();
        buffer[0] = ubo;
    }

    /// return true if command buffers recreation needed
    pub fn update_gpu_objects(
        &mut self,
        cpu_objects: &HashMap<ObjectId, GO>,
        camera: &Camera,
    ) -> bool {
        let mut c_buffers_recreate: bool = false;

        let aspect_ratio = self.renderer.as_ref().unwrap().aspect_ratio();

        let update_ubo: bool = match self.prev_camera {
            Some(prev_camera) => {
                if prev_camera.view_mat() != camera.view_mat()
                    || prev_camera.proj_mat(aspect_ratio) != camera.proj_mat(aspect_ratio)
                {
                    self.prev_camera = Some(*camera);
                    true
                } else {
                    false
                }
            }
            None => {
                self.prev_camera = Some(*camera);
                true
            }
        };

        for (id, cpu_object) in cpu_objects {
            if let Some(gpu_object) = self.gpu_objects.get(id) {
                match id {
                    ObjectId::Chunk(_) => {
                        if cpu_object.revision.is_some()
                            && gpu_object.revision.is_some()
                            && cpu_object.revision > gpu_object.revision
                        {
                            c_buffers_recreate = true;
                            self.update_gpu_object_mesh(id, cpu_object);
                        }
                    }
                };
                if update_ubo {
                    c_buffers_recreate = true;
                    self.update_gpu_object_ubo(id, cpu_object, camera);
                }
            } else {
                c_buffers_recreate = true;
                let gpu_object = self.build_gpu_object(cpu_object, camera);
                self.gpu_objects.insert(*id, gpu_object);
            };
        }
        c_buffers_recreate
    }
}

pub struct GPUObject {
    pub mesh: Arc<GPUMesh>,
    pub uniform_buffer: Arc<Subbuffer<[UBO]>>,
    pub descriptor_set: Arc<DescriptorSet>,
    pub revision: Option<u64>,
}

impl GPUObject {
    pub fn new(
        mesh: GPUMesh,
        uniform_buffer: Subbuffer<[UBO]>,
        descriptor_set: Arc<DescriptorSet>,
        revision: Option<u64>,
    ) -> Self {
        Self {
            mesh: Arc::new(mesh),
            uniform_buffer: Arc::new(uniform_buffer),
            descriptor_set,
            revision,
        }
    }
}
