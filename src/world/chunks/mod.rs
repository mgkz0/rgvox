pub mod chunk_tasks;
pub mod pos;

use std::collections::HashMap;
use std::sync::Arc;

use glam::Vec3;

use crate::objects::block::{Block, BlockMeta};
use crate::objects::mesh::{Mesh, V};
use crate::world::chunks::pos::LocalPos;
use crate::world::marching_cube_tables::{CORNERS, EDGE_TABLE, EDGES, TRI_TABLE};
use crate::world::*;

fn interpolate(a: Vec3, b: Vec3, da: f32, db: f32) -> Vec3 {
    let t = da / (da - db);
    a + (b - a) * t
}

pub struct Column {
    pub chunks: HashMap<i32, Chunk>,
}

impl Column {
    pub fn new(y: i32, chunk: Chunk) -> Self {
        Self {
            chunks: HashMap::from([(y, chunk)]),
        }
    }
    pub fn get(&self, y: &i32) -> Option<&Chunk> {
        self.chunks.get(y)
    }

    pub fn get_mut(&mut self, y: &i32) -> Option<&mut Chunk> {
        self.chunks.get_mut(y)
    }

    pub fn insert(&mut self, y: i32, chunk: Chunk) {
        self.chunks.insert(y, chunk);
    }
}

pub struct Chunk {
    pub mesh: Arc<Mesh>,
    pub is_dirty: bool,
    pub revision: u64,

    pub density: Arc<[i8; DENSITY_SIZE]>,
    pub density_materials: Arc<[u16; DENSITY_SIZE]>,
    pub blocks: Arc<[u16; CHUNK_SIZE]>,

    pub density_meta: Arc<HashMap<usize, BlockMeta>>,
    pub blocks_meta: Arc<HashMap<usize, BlockMeta>>,
}

impl Chunk {
    pub fn new() -> Self {
        Self {
            blocks: Arc::new([0; CHUNK_SIZE]),
            density: Arc::new([0; DENSITY_SIZE]),
            density_materials: Arc::new([0; DENSITY_SIZE]),
            blocks_meta: Arc::new(HashMap::new()),
            density_meta: Arc::new(HashMap::new()),
            is_dirty: false,
            mesh: Arc::new(Mesh::new(Vec::new(), Some(Vec::new()))),
            revision: 0,
        }
    }

    pub fn block_id(&self, pos: &LocalPos) -> u16 {
        self.blocks[pos.block_addr()] & BLOCK_ID_MASK
    }

    pub fn has_meta(&self, pos: &LocalPos) -> bool {
        self.blocks[pos.block_addr()] & META_FLAG != 0
    }

    pub fn set_block(&mut self, pos: &LocalPos, block: &Block) {
        let blocks = Arc::make_mut(&mut self.blocks);
        if !block.is_default() {
            let meta = BlockMeta::from_block(block);
            let blocks_meta = Arc::make_mut(&mut self.blocks_meta);
            blocks_meta.insert(pos.block_addr(), meta);
            blocks[pos.block_addr()] = block.id | META_FLAG;
        } else {
            blocks[pos.block_addr()] = block.id & BLOCK_ID_MASK;
        }
        self.is_dirty = true;
    }

    pub fn get_density_corners(density: &[i8; DENSITY_SIZE], pos: &LocalPos) -> [i8; 8] {
        let mut vals: [i8; 8] = [0; 8];
        for i in 0..8 {
            let corner = CORNERS[i];
            let (x, y, z) = (pos.x + corner[0], pos.y + corner[1], pos.z + corner[2]);
            let dens_pos = LocalPos::new(x, y, z);
            vals[i] = density[dens_pos.density_addr()];
        }
        vals
    }

    pub fn build_chunk_mesh(
        density: &[i8; DENSITY_SIZE],
        density_materials: &[u16; DENSITY_SIZE],
    ) -> Arc<Mesh> {
        let mut mesh = Mesh::new(Vec::new(), Some(Vec::new()));
        for addr in 0..CHUNK_SIZE {
            let cell_pos = LocalPos::from_block_addr(addr);
            let triangles = Self::get_density_triangles(&cell_pos, density);

            for t in triangles {
                let base = mesh.vertices.len() as u32;
                for pos in t {
                    let uv = [pos.x, pos.z];
                    mesh.vertices.push(V::new(
                        pos.to_vec3(),
                        density_materials[cell_pos.density_addr()],
                        uv,
                    ));
                }

                mesh.indices
                    .as_mut()
                    .unwrap()
                    .extend([base, base + 1, base + 2]);
            }
        }
        Arc::new(mesh)
    }

    pub fn get_density_triangles(
        cell_pos: &LocalPos,
        density: &[i8; DENSITY_SIZE],
    ) -> Vec<[LocalPos; 3]> {
        let den_vals = Self::get_density_corners(density, cell_pos);
        let mut cube_idx: usize = 0;

        for i in 0..8 {
            if den_vals[i] < 0 {
                cube_idx |= 1 << i;
            }
        }
        let edge_mask = EDGE_TABLE[cube_idx];
        if edge_mask == 0 {
            return Vec::new();
        };

        let mut edge_vertices_poses: [Option<LocalPos>; 12] = [None; 12];

        for edge in 0..12 {
            if edge_mask & (1 << edge) == 0 {
                continue;
            }

            let [a, b] = EDGES[edge];

            let ca = CORNERS[a];
            let cb = CORNERS[b];

            let pa = Vec3::new(cell_pos.x + ca[0], cell_pos.y + ca[1], cell_pos.z + ca[2]);
            let pb = Vec3::new(cell_pos.x + cb[0], cell_pos.y + cb[1], cell_pos.z + cb[2]);

            let pos = interpolate(pa, pb, den_vals[a] as f32, den_vals[b] as f32);
            edge_vertices_poses[edge] = Some(LocalPos::new(pos.x, pos.y, pos.z));
        }
        let mut result = Vec::new();
        let triangles = &TRI_TABLE[cube_idx];

        for i in (0..16).step_by(3) {
            let e0 = triangles[i];
            if e0 < 0 {
                break;
            }

            let e1 = triangles[i + 1];
            let e2 = triangles[i + 2];

            result.push([
                edge_vertices_poses[e0 as usize].unwrap(),
                edge_vertices_poses[e1 as usize].unwrap(),
                edge_vertices_poses[e2 as usize].unwrap(),
            ]);
        }

        result
    }
}
