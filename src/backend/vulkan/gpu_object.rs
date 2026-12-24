use std::collections::HashMap;
use std::sync::Arc;

use vulkano::buffer::{BufferUsage, Subbuffer};
use vulkano::descriptor_set::DescriptorSet;
use vulkano::descriptor_set::layout::DescriptorSetLayout;
use vulkano::memory::allocator::MemoryTypeFilter;
use vulkano::pipeline::Pipeline;

use crate::backend::vulkan::VulkanBackend;
use crate::objects::camera::Camera;
use crate::objects::mesh::{Mesh, V};
use crate::objects::ubo::{CameraUBO, ObjectUBO};
use crate::objects::{GO, ObjectId};

pub struct GPUMesh {
    pub vertices: Subbuffer<[V]>,
    pub indices: Option<Subbuffer<[u32]>>,
}

impl VulkanBackend {
    pub fn aspect_ratio(&self) -> f32 {
        let renderer = self.renderer.as_ref().unwrap();
        let extent = renderer.swapchain.image_extent();
        extent[0] as f32 / extent[1] as f32
    }

    pub fn descriptor_set_layout(&self, binding: usize) -> Arc<DescriptorSetLayout> {
        let renderer = self.renderer.as_ref().unwrap();
        let pipeline_layout = renderer.pipeline.layout();
        pipeline_layout.set_layouts()[binding].clone()
    }

    pub fn image_count(&self) -> usize {
        let renderer = self.renderer.as_ref().unwrap();
        renderer.color_images.len()
    }

    pub fn build_gpu_mesh(&self, mesh: Arc<Mesh>) -> GPUMesh {
        let vertices = self.get_gpu_buffer(
            &mesh.vertices,
            BufferUsage::VERTEX_BUFFER,
            MemoryTypeFilter::PREFER_DEVICE | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
        );
        let indices = match mesh.indices.as_ref() {
            Some(indices) => Some(self.get_gpu_buffer(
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
        let uniform_buffer = self.get_gpu_buffer(
            &[ubo],
            BufferUsage::UNIFORM_BUFFER,
            MemoryTypeFilter::PREFER_DEVICE | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
        );
        let descriptor_set =
            self.get_descriptor_set(self.descriptor_set_layout(0), uniform_buffer.clone());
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

    pub fn build_gpu_camera(&self, camera: &Camera) -> GPUCamera {
        let images_count = self.image_count();
        let ubo = camera.to_ubo(self.aspect_ratio());
        let layout = self.descriptor_set_layout(1);

        let mut uniform_buffers = Vec::new();
        let mut descriptor_sets = Vec::new();
        for _ in 0..images_count {
            let uniform_buffer = self.get_gpu_buffer(
                &[ubo],
                BufferUsage::UNIFORM_BUFFER,
                MemoryTypeFilter::PREFER_DEVICE | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
            );
            let descriptor_set = self.get_descriptor_set(layout.clone(), uniform_buffer.clone());
            uniform_buffers.push(Arc::new(uniform_buffer));
            descriptor_sets.push(descriptor_set);
        }
        GPUCamera {
            uniform_buffers,
            descriptor_sets,
        }
    }

    pub fn update_gpu_camera_ubo(&mut self, camera: &Camera, idx: usize) {
        let aspect_ratio = self.aspect_ratio();
        if let Some(gpu_camera) = &mut self.gpu_camera {
            let old_ubo = gpu_camera.uniform_buffers[idx].read().unwrap()[0];
            if old_ubo.view != camera.view_mat().to_cols_array_2d()
                || old_ubo.proj != camera.proj_mat(aspect_ratio).to_cols_array_2d()
            {
                let mut w_buffer = gpu_camera.uniform_buffers[idx].write().unwrap();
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
