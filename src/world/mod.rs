pub mod chunk;
pub mod column;
pub mod mc_tables;

use std::collections::{HashMap, VecDeque};

use glam::Vec3;

use self::{chunk::Chunk, column::Column};
use crate::{
    objects::{block::Block, mesh::Mesh},
    world::chunk::{ChunkPos, LocalPos},
};

pub const COL_SIZE: u16 = 32;
pub const CHUNK_HEIGHT: u16 = 64;
pub const DEF_CHUNK_IDX: i16 = 0;

// TODO
// 1. add chunk rendering
// 2. refactor renderer to support world rendering
// 3. add dynamic chunk loading
// 4. cleanup world api & add base world gen
pub struct World {
    pub spawn_pos: Vec3,

    // [0] - horizontal distance, [1] - vertical distance
    render_horizontal: u32,
    render_vertical: u32,
    columns: HashMap<u64, Column>,

    // now just flat world with fixed surface, add worldgen later
    pub surface_y: i32,
}

impl World {
    pub fn new(render_horizontal: u32, render_vertical: u32, spawn_pos: Vec3) -> Self {
        let spawn_chunk_pos = &ChunkPos::from_world_pos(&spawn_pos);
        let spawn_chunk = Chunk::flat(spawn_chunk_pos, spawn_pos.y as i32);
        let spawn_column = Column::new(spawn_chunk, spawn_chunk_pos);
        Self {
            spawn_pos,
            render_horizontal,
            render_vertical,
            columns: HashMap::from([(spawn_chunk_pos.col_addr(), spawn_column)]),
            surface_y: spawn_pos.y as i32,
        }
    }

    pub fn get_chunk(&self, chunk_pos: &ChunkPos) -> Option<&Chunk> {
        let Some(col) = self.columns.get(&chunk_pos.col_addr()) else {
            return None;
        };
        col.get(chunk_pos)
    }

    pub fn get_mut_chunk(&mut self, chunk_pos: &ChunkPos) -> Option<&mut Chunk> {
        let Some(col) = self.columns.get_mut(&chunk_pos.col_addr()) else {
            return None;
        };
        col.get_mut(chunk_pos)
    }

    pub fn set_block(&mut self, pos: &Vec3, block: &Block) {
        let chunk_pos = ChunkPos::from_world_pos(pos);
        let block_pos = LocalPos::from_world_pos(pos, false);
        let Some(chunk) = self.get_mut_chunk(&chunk_pos) else {
            return;
        };
        chunk.set_block(&block_pos, block);
    }

    fn check_vert_chunks_for_render(&self) {}

    pub fn get_render_chunks_meshes(&self, start_pos: &Vec3) -> Vec<Mesh> {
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

        let start_pos = ChunkPos::from_world_pos(start_pos);
        let mut queue = VecDeque::from([start_pos]);
        let mut meshes: Vec<Mesh> = Vec::new();

        while let Some(pos) = queue.pop_front() {
            for (dx, dz) in dirs_horz {
                let nx = pos.x + dx;
                let nz = pos.z + dz;
                if (nx - start_pos.x).abs() as u32 > self.render_vertical
                    || (nz - start_pos.z).abs() as u32 > self.render_horizontal
                {
                    continue;
                }
                let next_pos = ChunkPos::new(nx, start_pos.y, nz);
                let next_chunk = match self.get_chunk(&next_pos) {
                    Some(chunk) => chunk,
                    None => &Chunk::flat(&next_pos, self.surface_y),
                };

                // TODO add checks for vert chunks here,

                meshes.push(next_chunk.get_chunk_mesh());
            }
        }
        meshes
    }
}
