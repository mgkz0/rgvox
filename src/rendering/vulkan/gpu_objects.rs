use std::{collections::HashMap, sync::Arc};

use vulkano::{
    buffer::{BufferUsage, Subbuffer},
    descriptor_set::{DescriptorSet, WriteDescriptorSet},
    memory::allocator::MemoryTypeFilter,
};

use crate::{
    objects::{
        GO, ObjectId,
        camera::Camera,
        mesh::{Mesh, V},
        ubo::{CameraUBO, ObjectUBO},
    },
    rendering::vulkan::VulkanRender,
};

pub struct GPUMesh {
    pub vertices: Subbuffer<[V]>,
    pub indices: Option<Subbuffer<[u32]>>,
}

pub struct GPUObject {
    pub mesh: Arc<GPUMesh>,
    pub uniform_buffer: Arc<Subbuffer<[ObjectUBO]>>,
    pub descriptor_set: Arc<DescriptorSet>,
    pub revision: Option<u64>,
}

impl GPUObject {
    pub fn new(
        mesh: GPUMesh,
        uniform_buffer: Subbuffer<[ObjectUBO]>,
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

#[derive(Clone)]
pub struct GPUCamera {
    // for camera use Vecs now to syncronize between swapchain images because camera updates
    // frequently.
    pub uniform_buffers: Vec<Arc<Subbuffer<[CameraUBO]>>>,
    pub descriptor_sets: Vec<Arc<DescriptorSet>>,
}

impl VulkanRender {
    pub fn build_gpu_camera(&self, camera: &Camera, resources_count: usize) -> GPUCamera {
        let ubo = camera.to_ubo(self.aspect_ratio());

        let mut uniform_buffers = Vec::new();
        let mut descriptor_sets = Vec::new();
        for _ in 0..resources_count {
            let uniform_buffer = self.allocator.allocate_gpu_buffer(
                &[ubo],
                BufferUsage::UNIFORM_BUFFER,
                MemoryTypeFilter::PREFER_DEVICE | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
            );
            let descriptor_set = self.allocator.allocate_descriptor_set(
                self.descriptor_set_layout(1).clone(),
                WriteDescriptorSet::buffer(0, uniform_buffer.clone()),
            );
            uniform_buffers.push(Arc::new(uniform_buffer));
            descriptor_sets.push(descriptor_set);
        }
        GPUCamera {
            uniform_buffers,
            descriptor_sets,
        }
    }

    pub fn build_gpu_mesh(&self, mesh: Arc<Mesh>) -> GPUMesh {
        let vertices = self.allocator.allocate_gpu_buffer(
            &mesh.vertices,
            BufferUsage::VERTEX_BUFFER,
            MemoryTypeFilter::PREFER_DEVICE | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
        );
        let indices = match mesh.indices.as_ref() {
            Some(indices) => Some(self.allocator.allocate_gpu_buffer(
                &indices,
                BufferUsage::INDEX_BUFFER,
                MemoryTypeFilter::PREFER_DEVICE | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
            )),
            None => None,
        };
        GPUMesh { vertices, indices }
    }

    pub fn build_gpu_object(&self, object: &GO) -> GPUObject {
        let ubo = object.to_ubo();
        let uniform_buffer = self.allocator.allocate_gpu_buffer(
            &[ubo],
            BufferUsage::UNIFORM_BUFFER,
            MemoryTypeFilter::PREFER_DEVICE | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
        );
        let descriptor_set = self.allocator.allocate_descriptor_set(
            self.descriptor_set_layout(0),
            WriteDescriptorSet::buffer(0, uniform_buffer.clone()),
        );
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

    pub fn update_gpu_camera_ubo(&mut self, camera: &Camera, resource_idx: usize) {
        let aspect_ratio = self.aspect_ratio();
        if let Some(gpu_camera) = &mut self.gpu_camera {
            let old_ubo = gpu_camera.uniform_buffers[resource_idx].read().unwrap()[0];
            if old_ubo.view != camera.view_mat().to_cols_array_2d()
                || old_ubo.proj != camera.proj_mat(aspect_ratio).to_cols_array_2d()
            {
                let mut w_buffer = gpu_camera.uniform_buffers[resource_idx].write().unwrap();
                w_buffer[0] = camera.to_ubo(aspect_ratio);
            }
        } else {
            return;
        }
    }

    fn update_gpu_object_ubo(&mut self, id: &ObjectId, cpu_object: &GO) {
        let ubo = cpu_object.to_ubo();
        let Some(gpu_object) = self.gpu_objects.get_mut(id) else {
            return;
        };
        let mut buffer = gpu_object.uniform_buffer.write().unwrap();
        buffer[0] = ubo;
    }

    /// return true if command buffers recreation needed
    pub fn update_gpu_objects(&mut self, cpu_objects: &HashMap<ObjectId, GO>) -> bool {
        let mut c_buffers_recreate: bool = false;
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
                    _ => continue,
                };
            } else {
                c_buffers_recreate = true;
                let gpu_object = self.build_gpu_object(cpu_object);
                self.gpu_objects.insert(*id, gpu_object);
            };
        }
        c_buffers_recreate
    }
}
