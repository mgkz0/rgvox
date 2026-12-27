pub mod chunk_tasks;
pub mod pos;

use std::collections::HashMap;
use std::sync::Arc;

use glam::Vec3;
use rand::{Rng, RngExt};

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

    pub density_points: Arc<[i8; DENSITY_SIZE]>,
    pub density_cells: Arc<[u16; CHUNK_SIZE]>,
    pub blocks: Arc<[u16; CHUNK_SIZE]>,

    pub density_cells_meta: Arc<HashMap<usize, BlockMeta>>,
    pub blocks_meta: Arc<HashMap<usize, BlockMeta>>,
}

impl Chunk {
    fn generate_density(world_y: i32, surface_y: i32) -> i8 {
        let value = surface_y - world_y;
        value.clamp(-127, 127) as i8
    }

    pub fn empty() -> Self {
        Self {
            blocks: Arc::new([0; CHUNK_SIZE]),
            density_cells: Arc::new([0; CHUNK_SIZE]),
            density_points: Arc::new([0; DENSITY_SIZE]),
            blocks_meta: Arc::new(HashMap::new()),
            density_cells_meta: Arc::new(HashMap::new()),
            is_dirty: false,
            mesh: Arc::new(Mesh::new(Vec::new(), Some(Vec::new()))),
            revision: 0,
        }
    }

    pub fn flat(y: i32, surface_y: i32) -> Self {
        let mut chunk = Self::empty();
        let density_cells = Arc::make_mut(&mut chunk.density_cells);
        let density_points = Arc::make_mut(&mut chunk.density_points);
        for (addr, d) in density_points.iter_mut().enumerate() {
            let loc_pos = LocalPos::from_addr(addr, true);
            let world_y = y * DENSITY_Y as i32 + loc_pos.y as i32;
            //let val = Self::generate_density(world_y, surface_y);

            let val = Self::generate_density(world_y, rand::rng().random_range(10..=11));
            *d = val;
        }
        chunk.mesh = Self::build_chunk_mesh(density_points, density_cells);
        chunk
    }

    pub fn block_id(&self, pos: &LocalPos) -> u16 {
        self.blocks[pos.addr()] & BLOCK_ID_MASK
    }

    pub fn has_meta(&self, pos: &LocalPos) -> bool {
        self.blocks[pos.addr()] & META_FLAG != 0
    }

    pub fn set_block(&mut self, pos: &LocalPos, block: &Block) {
        let blocks = Arc::make_mut(&mut self.blocks);
        if !block.is_default() {
            let meta = BlockMeta::from_block(block);
            let blocks_meta = Arc::make_mut(&mut self.blocks_meta);
            blocks_meta.insert(pos.addr(), meta);
            blocks[pos.addr()] = block.id | META_FLAG;
        } else {
            blocks[pos.addr()] = block.id & BLOCK_ID_MASK;
        }
        self.is_dirty = true;
    }

    pub fn get_density_corners(density: &[i8; DENSITY_SIZE], pos: &LocalPos) -> [i8; 8] {
        let mut vals: [i8; 8] = [0; 8];
        for i in 0..8 {
            let corner = CORNERS[i];
            let (x, y, z) = (pos.x + corner[0], pos.y + corner[1], pos.z + corner[2]);
            let dens_pos = LocalPos::new(x, y, z, DENSITY_X_Z, DENSITY_Y);
            vals[i] = density[dens_pos.addr()];
        }
        vals
    }

    pub fn build_chunk_mesh(
        density_points: &[i8; DENSITY_SIZE],
        density_cells: &[u16; CHUNK_SIZE],
    ) -> Arc<Mesh> {
        let mut mesh = Mesh::new(Vec::new(), Some(Vec::new()));
        for (addr, material_id) in density_cells.iter().enumerate() {
            let cell_pos = LocalPos::from_addr(addr, false);
            let triangles = Self::get_density_triangles(&cell_pos, density_points);

            for t in triangles {
                let base = mesh.vertices.len() as u32;
                for pos in t {
                    let uv = [pos.x, pos.z];
                    mesh.vertices.push(V::new(pos, *material_id, uv));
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
        density_points: &[i8; DENSITY_SIZE],
    ) -> Vec<[Vec3; 3]> {
        let den_vals = Self::get_density_corners(density_points, &cell_pos);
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

        let mut edge_vertices_poses: [Option<Vec3>; 12] = [None; 12];

        for edge in 0..12 {
            if edge_mask & (1 << edge) == 0 {
                continue;
            }

            let [a, b] = EDGES[edge];

            let ca = CORNERS[a];
            let cb = CORNERS[b];

            let pa = Vec3::new(
                (cell_pos.x + ca[0]) as f32,
                (cell_pos.y + ca[1]) as f32,
                (cell_pos.z + ca[2]) as f32,
            );
            let pb = Vec3::new(
                (cell_pos.x + cb[0]) as f32,
                (cell_pos.y + cb[1]) as f32,
                (cell_pos.z + cb[2]) as f32,
            );

            let pos = interpolate(pa, pb, den_vals[a] as f32, den_vals[b] as f32);
            edge_vertices_poses[edge] = Some(pos);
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

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use crate::world::{
        CHUNK_X_Z, CHUNK_Y,
        chunks::pos::{ChunkPos, LocalPos},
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
