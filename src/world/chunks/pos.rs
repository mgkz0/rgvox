use glam::Vec3;

use crate::world::*;

fn morton_encode(v: i32) -> u64 {
    let mut v = v as u64;
    v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v << 8)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v << 2)) & 0x3333_3333_3333_3333;
    v = (v | (v << 1)) & 0x5555_5555_5555_5555;
    v
}

fn morton_decode(v: u64) -> i32 {
    let mut v = v & 0x5555_5555_5555_5555;
    v = (v | (v >> 1)) & 0x3333_3333_3333_3333;
    v = (v | (v >> 2)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v >> 4)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v >> 8)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v >> 16)) & 0x0000_0000_FFFF_FFFF;
    v as i32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
    pub fn from_world_pos(pos: &Vec3) -> Self {
        let i_pos = pos.floor().as_ivec3();
        let x = i_pos.x.div_euclid(CHUNK_X_Z as i32);
        let z = i_pos.z.div_euclid(CHUNK_X_Z as i32);
        let y = i_pos.y.div_euclid(CHUNK_Y as i32);
        Self::new(x, y, z)
    }

    pub fn column_addr(&self) -> u64 {
        morton_encode(self.x) | morton_encode(self.z) << 1
    }

    pub fn from_column_addr(addr: u64, y: i32) -> Self {
        let x = morton_decode(addr);
        let z = morton_decode(addr >> 1);
        Self::new(x, y, z)
    }

    pub fn neighboors_x_z(&self) -> [ChunkPos; 4] {
        let (x, y, z) = (self.x, self.y, self.z);
        [
            ChunkPos::new(x + 1, y, z),
            ChunkPos::new(x - 1, y, z),
            ChunkPos::new(x, y, z + 1),
            ChunkPos::new(x, y, z - 1),
        ]
    }

    pub fn neighbors_y(&self) -> [ChunkPos; 2] {
        [
            ChunkPos::new(self.x, self.y - 1, self.z),
            ChunkPos::new(self.x, self.y + 1, self.z),
        ]
    }

    pub fn to_vec3(&self) -> Vec3 {
        Vec3::new(
            (self.x * CHUNK_X_Z as i32) as f32,
            (self.y * CHUNK_Y as i32) as f32,
            (self.z * CHUNK_X_Z as i32) as f32,
        )
    }
}

#[derive(Clone, Copy)]
pub struct LocalPos {
    pub max_x_z: u32,
    pub max_y: u32,
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl LocalPos {
    pub fn new(x: u32, y: u32, z: u32, max_x_z: u32, max_y: u32) -> Self {
        Self {
            max_x_z,
            max_y,
            x,
            y,
            z,
        }
    }

    pub fn area(&self) -> usize {
        self.max_x_z as usize * self.max_x_z as usize
    }

    pub fn addr(&self) -> usize {
        self.y as usize * self.area() + self.z as usize * self.max_x_z as usize + self.x as usize
    }

    fn sizes(is_density: bool) -> (u32, u32) {
        let (max_x_z, max_y) = match is_density {
            true => (DENSITY_X_Z, DENSITY_Y),
            false => (CHUNK_X_Z, CHUNK_Y),
        };
        (max_x_z, max_y)
    }

    pub fn from_addr(addr: usize, is_density: bool) -> Self {
        let (max_x_z, max_y) = Self::sizes(is_density);
        let addr = addr as u32;
        let y = addr / (max_x_z * max_x_z);
        let x = addr % max_x_z;
        let z = (addr / max_x_z) % max_x_z;
        Self::new(x, y, z, max_x_z, max_y)
    }

    pub fn from_world_pos(pos: &Vec3, is_density: bool) -> Self {
        let (max_x_z, max_y) = Self::sizes(is_density);
        let chunk_pos = ChunkPos::from_world_pos(pos);
        let pos = pos.floor().as_ivec3();
        let x = (pos.x as i32 - chunk_pos.x * CHUNK_X_Z as i32) as u32;
        let z = (pos.z as i32 - chunk_pos.z * CHUNK_X_Z as i32) as u32;
        let y = (pos.y as i32 - chunk_pos.y * CHUNK_Y as i32) as u32;
        Self::new(x, y, z, max_x_z, max_y)
    }

    pub fn from_world_chunk_pos(pos: &Vec3, chunk_pos: &ChunkPos, is_density: bool) -> Self {
        let (max_x_z, max_y) = Self::sizes(is_density);
        let pos = pos.floor().as_ivec3();
        let x = (pos.x as i32 - chunk_pos.x * CHUNK_X_Z as i32) as u32;
        let z = (pos.z as i32 - chunk_pos.z * CHUNK_X_Z as i32) as u32;
        let y = (pos.y as i32 - chunk_pos.y * CHUNK_Y as i32) as u32;
        Self::new(x, y, z, max_x_z, max_y)
    }

    fn check_chunk_bound(v: u32, size: u32) -> i32 {
        if v.abs_diff(size) <= LAZY_BLOCKS_NEAR_CHUNK_BOUND {
            return 1;
        } else if v.abs_diff(0) <= LAZY_BLOCKS_NEAR_CHUNK_BOUND {
            return -1;
        } else {
            return 0;
        }
    }

    pub fn near_chunk_bounds(&self) -> (i32, i32, i32) {
        (
            Self::check_chunk_bound(self.x, self.max_x_z),
            Self::check_chunk_bound(self.y, self.max_y),
            Self::check_chunk_bound(self.z, self.max_x_z),
        )
    }

    pub fn to_world_pos(&self, chunk_pos: &ChunkPos) -> Vec3 {
        Vec3::new(
            self.x as f32 + (chunk_pos.x * CHUNK_X_Z as i32) as f32,
            self.y as f32 + (chunk_pos.y * CHUNK_Y as i32) as f32,
            self.z as f32 + (chunk_pos.z * CHUNK_X_Z as i32) as f32,
        )
    }

    pub fn to_vec3(&self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32)
    }
}
