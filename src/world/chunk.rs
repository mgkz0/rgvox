use std::collections::HashMap;
use std::sync::Arc;

use glam::Vec3;

use crate::objects::block::{Block, BlockMeta};
use crate::objects::mesh::{Mesh, V};
use crate::world::mc_tables::{CORNERS, EDGE_TABLE, EDGES, TRI_TABLE};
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

fn interpolate(a: Vec3, b: Vec3, da: f32, db: f32) -> Vec3 {
    let t = da / (da - db);
    a + (b - a) * t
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
        let x = pos.x.floor() as i32 / CHUNK_X_Z as i32;
        let z = pos.z.floor() as i32 / CHUNK_X_Z as i32;
        let y = pos.y.floor() as i32 / CHUNK_Y as i32;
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

pub struct LocalPos {
    max_x_z: u32,
    max_y: u32,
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
        (self.max_x_z * self.max_x_z) as usize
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
        let x = (pos.x - (chunk_pos.x * max_x_z as i32)) as u32;
        let z = (pos.z - (chunk_pos.z * max_x_z as i32)) as u32;
        let y = (pos.y - (chunk_pos.y * max_y as i32)) as u32;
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
            self.x as f32 + (chunk_pos.x * self.max_x_z as i32) as f32,
            self.y as f32 + (chunk_pos.y * self.max_y as i32) as f32,
            self.z as f32 + (chunk_pos.z * self.max_x_z as i32) as f32,
        )
    }
}

pub struct Chunk {
    pub mesh: Arc<Mesh>,
    pub is_dirty: bool,
    pub density: Arc<[i8; DENSITY_SIZE]>,
    blocks: Arc<HashMap<usize, u16>>,
    blocks_meta: Arc<HashMap<usize, BlockMeta>>,
    pub revision: u64,
}

impl Chunk {
    fn generate_density(world_y: i32, surface_y: i32) -> i8 {
        let value = surface_y - world_y;
        value.clamp(-127, 127) as i8
    }

    pub fn empty() -> Self {
        Self {
            density: Arc::new([0; DENSITY_SIZE]),
            blocks: Arc::new(HashMap::new()),
            blocks_meta: Arc::new(HashMap::new()),
            is_dirty: false,
            mesh: Arc::new(Mesh::new(Vec::new(), Some(Vec::new()))),
            revision: 0,
        }
    }

    pub fn flat(y: i32, surface_y: i32) -> Self {
        let mut chunk = Self::empty();
        let density = Arc::make_mut(&mut chunk.density);
        for (addr, d) in density.iter_mut().enumerate() {
            let loc_pos = LocalPos::from_addr(addr, true);
            let world_y = y * DENSITY_Y as i32 + loc_pos.y as i32;
            let val = Self::generate_density(world_y, surface_y);
            *d = val;
        }
        let mesh = Self::build_chunk_mesh(density);
        chunk.mesh = mesh;
        chunk
    }

    pub fn block_id(&self, pos: &LocalPos) -> u16 {
        self.blocks[&pos.addr()] & BLOCK_ID_MASK
    }

    pub fn has_meta(&self, pos: &LocalPos) -> bool {
        self.blocks[&pos.addr()] & META_FLAG != 0
    }

    pub fn set_block(&mut self, pos: &LocalPos, block: &Block) {
        let blocks = Arc::make_mut(&mut self.blocks);
        if !block.is_default() {
            let meta = BlockMeta::from_block(block);
            let blocks_meta = Arc::make_mut(&mut self.blocks_meta);
            blocks_meta.insert(pos.addr(), meta);
            blocks.insert(pos.addr(), block.id | META_FLAG);
        } else {
            blocks.insert(pos.addr(), block.id & BLOCK_ID_MASK);
        }
        self.is_dirty = true;
    }

    fn get_density_corners(density: &[i8; DENSITY_SIZE], pos: &LocalPos) -> [i8; 8] {
        let mut vals: [i8; 8] = [0; 8];
        for i in 0..8 {
            let corner = CORNERS[i];
            let (x, y, z) = (pos.x + corner[0], pos.y + corner[1], pos.z + corner[2]);
            let dens_pos = LocalPos::new(x, y, z, DENSITY_X_Z, DENSITY_Y);
            vals[i] = density[dens_pos.addr()];
        }
        vals
    }

    pub fn build_chunk_mesh(density: &[i8; DENSITY_SIZE]) -> Arc<Mesh> {
        let mut mesh = Mesh::new(Vec::new(), Some(Vec::new()));
        for addr in 0..CHUNK_SIZE {
            let pos = LocalPos::from_addr(addr, false);
            Self::polygonize_cell(pos, &mut mesh, density);
        }
        Arc::new(mesh)
    }

    fn polygonize_cell(b_pos: LocalPos, mesh: &mut Mesh, density: &[i8; DENSITY_SIZE]) {
        let den_vals = Self::get_density_corners(density, &b_pos);
        let mut cube_idx: usize = 0;

        for i in 0..8 {
            if den_vals[i] < 0 {
                cube_idx |= 1 << i;
            }
        }
        let edge_mask = EDGE_TABLE[cube_idx];
        if edge_mask == 0 {
            return;
        };

        let mut edge_vertices: [Option<u32>; 12] = [None; 12];
        for edge in 0..12 {
            if edge_mask & (1 << edge) == 0 {
                continue;
            }

            let [a, b] = EDGES[edge];

            let ca = CORNERS[a];
            let cb = CORNERS[b];

            let pa = Vec3::new(
                (b_pos.x + ca[0]) as f32,
                (b_pos.y + ca[1]) as f32,
                (b_pos.z + ca[2]) as f32,
            );
            let pb = Vec3::new(
                (b_pos.x + cb[0]) as f32,
                (b_pos.y + cb[1]) as f32,
                (b_pos.z + cb[2]) as f32,
            );

            let pos = interpolate(pa, pb, den_vals[a] as f32, den_vals[b] as f32);

            edge_vertices[edge] = Some(mesh.vertices.len() as u32);

            mesh.vertices.push(V::new(pos, Vec3::ONE));
        }

        let triangles = &TRI_TABLE[cube_idx];
        for i in (0..16).step_by(3) {
            let e0 = triangles[i];
            let e1 = triangles[i + 1];
            let e2 = triangles[i + 2];
            if e0 < 0 {
                break;
            };

            if let Some(indices) = mesh.indices.as_mut() {
                indices.push(edge_vertices[e0 as usize].unwrap());
                indices.push(edge_vertices[e1 as usize].unwrap());
                indices.push(edge_vertices[e2 as usize].unwrap());
            }
        }
    }
}

pub enum ChunkTask {
    BuildMesh {
        pos: ChunkPos,
        density: Arc<[i8; DENSITY_SIZE]>,
        revision: u64,
    },
    Generation {
        pos: ChunkPos,
        surface_y: i32,
    },
    Stop,
}

impl ChunkTask {
    pub fn execute(self) -> ChunkTaskRes {
        match self {
            Self::BuildMesh {
                pos,
                density,
                revision,
            } => {
                let mesh = Chunk::build_chunk_mesh(&density);
                ChunkTaskRes::BuildMesh {
                    pos,
                    mesh,
                    revision: revision + 1,
                }
            }
            Self::Generation { pos, surface_y } => {
                let chunk = Chunk::flat(pos.y, surface_y);
                ChunkTaskRes::Generation { pos, chunk }
            }
            Self::Stop => ChunkTaskRes::Stop,
        }
    }
}

pub enum ChunkTaskRes {
    BuildMesh {
        pos: ChunkPos,
        mesh: Arc<Mesh>,
        revision: u64,
    },
    Generation {
        pos: ChunkPos,
        chunk: Chunk,
    },
    Stop,
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use crate::world::{
        CHUNK_X_Z, CHUNK_Y,
        chunk::{ChunkPos, LocalPos},
    };
    // (world_pos, chunk_pos, block_loc_pos)
    fn get_test_poses() -> [(Vec3, ChunkPos, LocalPos); 4] {
        [
            (
                Vec3::new(15.0, 6.0, 46.0),
                ChunkPos::new(0, 0, 2),
                LocalPos::new(15, 6, 14, CHUNK_X_Z, CHUNK_Y),
            ),
            (
                Vec3::new(-76.0, 100.0, 0.0),
                ChunkPos::new(-5, 0, 0),
                LocalPos::new(4, 100, 0, CHUNK_X_Z, CHUNK_Y),
            ),
            (
                Vec3::new(-33.0, 10.0, -67.0),
                ChunkPos::new(-3, 0, -5),
                LocalPos::new(15, 10, 13, CHUNK_X_Z, CHUNK_Y),
            ),
            (
                Vec3::new(0.0, 0.0, 0.0),
                ChunkPos::new(0, 0, 0),
                LocalPos::new(0, 0, 0, CHUNK_X_Z, CHUNK_Y),
            ),
        ]
    }

    #[test]
    fn test_world_to_chunk_and_block_pos() {
        let poses = get_test_poses();
        for (w_pos, c_test, b_test) in &poses {
            let c_pos = ChunkPos::from_world_pos(w_pos);
            let b_pos = LocalPos::from_world_pos(w_pos, false);
            assert!(c_pos.x == c_test.x && c_pos.y == c_test.y && c_pos.z == c_test.z);
            assert!(b_pos.x == b_test.x && b_pos.y == b_test.y && b_pos.z == b_test.z);
        }
    }
}
