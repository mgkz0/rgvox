use std::collections::{HashMap, HashSet, VecDeque};

use crate::world::chunk::{Chunk, ChunkPos};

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

    pub fn chunk_chunk_for_render(&mut self, y: i32, surface_y: i32, with_creation: bool) {
        match self.get_mut(&y) {
            Some(chunk) => {
                if chunk.is_dirty {
                    chunk.build_chunk_mesh();
                } else {
                    return;
                }
            }
            None => {
                if with_creation {
                    self.insert(y, Chunk::flat(y, surface_y));
                } else {
                    return;
                }
            }
        };
    }

    pub fn check_vert_chunks_for_render(
        &mut self,
        start_y: i32,
        surface_y: i32,
        render_vertical: u32,
    ) {
        let dirs_vert: [i32; 2] = [1, -1];
        let mut queue = VecDeque::from([start_y]);
        let mut visited: HashSet<i32> = HashSet::new();

        while let Some(y) = queue.pop_front() {
            for dy in dirs_vert {
                let ny = y + dy;
                if (ny - start_y).abs() as u32 > render_vertical {
                    continue;
                };
                // for vertical chunks don't create new chunks if didn't exits
                self.chunk_chunk_for_render(ny, surface_y, false);

                if !visited.contains(&ny) {
                    visited.insert(ny);
                    queue.push_back(ny);
                }
            }
        }
    }
}
