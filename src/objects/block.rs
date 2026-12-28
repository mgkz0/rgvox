use glam::Vec3;

use crate::objects::GO;
use crate::physics::collision::Collider;

// TODO ADD Block durability field to Block & BlockMeta
pub struct Block {
    pub id: u16,
    pub obj: GO,
    pub collider: Option<Collider>,
}

impl Block {
    pub fn new(id: u16, obj: GO, collider: Option<Collider>) -> Self {
        Self { id, obj, collider }
    }

    pub fn is_default(&self) -> bool {
        self.obj.rot.to_array() == [0.0, 0.0, 0.0] && self.obj.scale == Vec3::ONE
    }
}

#[derive(Clone, Copy)]
pub enum CollisionType {
    AABB,
    Sphere,
    Mesh,
    None,
}

impl CollisionType {
    pub fn from_collider(collider: Option<Collider>) -> Self {
        let Some(collider) = collider else {
            return Self::None;
        };
        match collider {
            Collider::AABB { .. } => Self::AABB,
            Collider::Sphere { .. } => Self::Sphere,
            Collider::Mesh => Self::Mesh,
            _ => Self::None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct BlockMeta {
    pub rot: [u16; 3],
    pub col: CollisionType,
    // TODO ADD Block durability field to Block & BlockMeta
}

impl BlockMeta {
    pub fn from_block(block: &Block) -> Self {
        let col = CollisionType::from_collider(block.collider);
        let rot = block.obj.rot.as_u16vec3().to_array();
        Self { rot, col }
    }
}
