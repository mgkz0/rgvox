use std::sync::Arc;

use glam::{EulerRot, Mat4, Vec3};

use crate::{
    objects::{mesh::Mesh, ubo::ObjectUBO},
    world::chunks::pos::ChunkPos,
};

pub mod block;
pub mod camera;
pub mod collision;
pub mod material;
pub mod mesh;
pub mod player;
pub mod ubo;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub enum ObjectId {
    Chunk(ChunkPos),
    Player(u32),
}

// Game Object
pub struct GO {
    pub id: ObjectId,
    pub mesh: Arc<Mesh>,
    pub pos: Vec3,
    pub rot: Vec3,
    pub scale: Vec3,
    pub revision: Option<u64>,
}

impl GO {
    pub fn new(
        mesh: Arc<Mesh>,
        pos: Vec3,
        rot: Vec3,
        scale: Vec3,
        revision: Option<u64>,
        id: ObjectId,
    ) -> Self {
        Self {
            mesh,
            pos,
            rot,
            scale,
            revision,
            id,
        }
    }

    pub fn translate_mat(&self) -> Mat4 {
        glam::Mat4::from_translation(self.pos)
    }

    pub fn rot_mat(&self) -> Mat4 {
        glam::Mat4::from_euler(EulerRot::XYZ, self.rot.x, self.rot.y, self.rot.z)
    }

    pub fn scale_mat(&self) -> Mat4 {
        glam::Mat4::from_scale(self.scale)
    }

    pub fn model_mat(&self) -> Mat4 {
        self.translate_mat() * self.rot_mat() * self.scale_mat()
    }

    pub fn to_ubo(&self) -> ObjectUBO {
        ObjectUBO::new(self.model_mat())
    }
}
