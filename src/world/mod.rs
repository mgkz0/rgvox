pub mod chunk;
pub mod column;
pub mod mc_tables;

use std::collections::{HashMap, HashSet, VecDeque};

use glam::Vec3;

use self::{chunk::Chunk, column::Column};
use crate::{
    objects::{GO, block::Block},
    world::chunk::{ChunkPos, LocalPos},
};

pub const CHUNK_X_Z: u32 = 16;
pub const CHUNK_Y: u32 = 256;
pub const CHUNK_SIZE: usize = (CHUNK_X_Z * CHUNK_X_Z * CHUNK_Y) as usize;
pub const DEF_VERT_BASE_CHUNK_Y: i32 = 0;
pub const LAZY_BLOCKS_NEAR_CHUNK_BOUND: u32 = 4;
pub const ACTIVE_VERT_CHUNKS_COUNT: u32 = 2;
// Block encodings: 1 bit of blocks - if 1 that mean that block have meta, if 0 that mean they not.
// Other 15 bits just block_id. Block meta optional, by default blocks don't have a meta mappings.
pub const META_FLAG: u16 = 1 << 15;
pub const BLOCK_ID_MASK: u16 = !META_FLAG;

// DENSITY ENCODINGS FOR MARCHING CUBES TERRAIN
pub const DENSITY_X_Z: u32 = 17;
pub const DENSITY_Y: u32 = 257;
pub const DENSITY_SIZE: usize = (DENSITY_X_Z * DENSITY_X_Z * DENSITY_Y) as usize;

// TODO
// 1. add multi-threads chunk loading
// 2. cleanup world api & add base world gen
pub struct World {
    pub spawn_pos: Vec3,
    render_horizontal: u32,
    render_vertical: u32,
    columns: HashMap<u64, Column>,
    prev_pos: Option<ChunkPos>,
    // now just flat world with fixed surface, add worldgen later
    pub surface_y: i32,
}

impl World {
    pub fn new(render_horizontal: u32, render_vertical: u32, spawn_pos: Vec3) -> Self {
        let spawn_chunk_pos = ChunkPos::from_world_pos(&spawn_pos);
        let spawn_chunk = Chunk::flat(spawn_chunk_pos.y, spawn_pos.y as i32);
        let spawn_column = Column::new(spawn_chunk_pos.y, spawn_chunk);
        Self {
            spawn_pos,
            render_horizontal,
            render_vertical,
            columns: HashMap::from([(spawn_chunk_pos.column_addr(), spawn_column)]),
            surface_y: spawn_pos.y as i32,
            prev_pos: None,
        }
    }

    pub fn get_chunk(&self, chunk_pos: &ChunkPos) -> Option<&Chunk> {
        let Some(col) = self.columns.get(&chunk_pos.column_addr()) else {
            return None;
        };
        col.get(&chunk_pos.y)
    }

    pub fn get_mut_chunk(&mut self, chunk_pos: &ChunkPos) -> Option<&mut Chunk> {
        let Some(col) = self.columns.get_mut(&chunk_pos.column_addr()) else {
            return None;
        };
        col.get_mut(&chunk_pos.y)
    }

    pub fn set_block(&mut self, pos: &Vec3, block: &Block) {
        let chunk_pos = ChunkPos::from_world_pos(pos);
        let block_pos = LocalPos::from_world_pos(pos, false);
        let Some(chunk) = self.get_mut_chunk(&chunk_pos) else {
            return;
        };
        chunk.set_block(&block_pos, block);
    }

    pub fn update_render_chunks(&mut self, start_pos: &ChunkPos, is_lazy: bool) {
        let dirs_horz: [(i32, i32); 8] = [
            (-1, 0),
            (0, -1),
            (1, 0),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ];
        let mut queue = VecDeque::from([*start_pos]);
        let mut visited: HashSet<ChunkPos> = HashSet::new();

        while let Some(pos) = queue.pop_front() {
            for (dx, dz) in dirs_horz {
                let nx = pos.x + dx;
                let nz = pos.z + dz;
                if (nx - start_pos.x).abs() as u32 > self.render_horizontal
                    || (nz - start_pos.z).abs() as u32 > self.render_horizontal
                {
                    continue;
                }
                let next_pos = ChunkPos::new(nx, start_pos.y, nz);
                match self.columns.get_mut(&next_pos.column_addr()) {
                    Some(column) => {
                        column.chunk_chunk_for_render(next_pos.y, self.surface_y, !is_lazy);
                        column.check_vert_chunks_for_render(
                            next_pos.y,
                            self.surface_y,
                            self.render_vertical,
                        );
                    }
                    None => {
                        self.columns.insert(
                            next_pos.column_addr(),
                            Column::new(next_pos.y, Chunk::flat(next_pos.y, self.surface_y)),
                        );
                    }
                };
                if !visited.contains(&next_pos) {
                    visited.insert(next_pos);
                    queue.push_back(next_pos);
                }
            }
        }
    }

    fn check_column_with_creation(&mut self, pos: &ChunkPos) {
        match self.columns.get_mut(&pos.column_addr()) {
            Some(column) => {
                if column.get(&pos.y).is_some() {
                    return;
                } else {
                    column.insert(pos.y, Chunk::flat(pos.y, self.surface_y));
                }
            }
            None => {
                self.columns.insert(
                    pos.column_addr(),
                    Column::new(pos.y, Chunk::flat(pos.y, self.surface_y)),
                );
            }
        };
    }

    fn check_near_chunks_poses(&mut self, is_lazy: bool, pos: &ChunkPos, local_pos: &LocalPos) {
        let (near_x, near_y, near_z) = local_pos.near_chunk_bounds();
        // For non-lazy creation - doesn't create new chunks near x & z bounds here - it been created later using
        // classic rendering
        if near_x != 0 && is_lazy {
            let new_pos = ChunkPos::new(pos.x + near_x, pos.y, pos.z);
            self.check_column_with_creation(&new_pos);
        };

        if near_z != 0 && is_lazy {
            let new_pos = ChunkPos::new(pos.x, pos.y, pos.z + near_z);
            self.check_column_with_creation(&new_pos);
        };

        // for y check & create every time
        if near_y != 0 {
            let new_pos = ChunkPos::new(pos.x, pos.y + near_y, pos.z);
            self.check_column_with_creation(&new_pos);
        }
    }

    pub fn update(&mut self, player_pos: &Vec3) {
        let chunk_pos = ChunkPos::from_world_pos(player_pos);
        let local_pos = LocalPos::from_world_pos(player_pos, false);

        let is_lazy = chunk_pos.y.abs_diff(DEF_VERT_BASE_CHUNK_Y) > ACTIVE_VERT_CHUNKS_COUNT;
        self.check_near_chunks_poses(is_lazy, &chunk_pos, &local_pos);
        if self.prev_pos.is_none() {
            self.update_render_chunks(&chunk_pos, is_lazy);
            self.prev_pos = Some(chunk_pos);
        } else if let Some(prev_pos) = self.prev_pos {
            if prev_pos != chunk_pos {
                self.update_render_chunks(&chunk_pos, is_lazy);
                self.prev_pos = Some(chunk_pos);
            } else {
                for column in self.columns.values_mut() {
                    column.chunk_chunk_for_render(chunk_pos.y, self.surface_y, is_lazy);
                    column.check_vert_chunks_for_render(
                        chunk_pos.y,
                        self.surface_y,
                        self.render_vertical,
                    );
                }
            }
        }
    }

    pub fn chunk_objects(&self) -> Vec<GO> {
        self.columns
            .iter()
            .flat_map(|(addr, column)| {
                column.chunks.iter().filter_map(|(y, chunk)| {
                    if chunk.mesh.vertices.is_empty() {
                        return None;
                    }
                    Some(GO::new(
                        chunk.mesh.clone(),
                        ChunkPos::from_column_addr(*addr, *y).to_vec3(),
                        Vec3::ZERO,
                        Vec3::ONE,
                    ))
                })
            })
            .collect()
    }
}
