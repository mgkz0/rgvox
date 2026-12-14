use std::collections::VecDeque;

use crate::world::chunk::{Chunk, ChunkPos};

pub struct Column {
    chunks: VecDeque<Chunk>,
    base: i32,
}

impl Column {
    pub fn new(chunk: Chunk, pos: &ChunkPos) -> Self {
        Self {
            chunks: VecDeque::from([chunk]),
            base: pos.y,
        }
    }
    pub fn chunk_addr(&self, pos: &ChunkPos) -> usize {
        (pos.y - self.base) as usize
    }

    pub fn get(&self, pos: &ChunkPos) -> Option<&Chunk> {
        self.chunks.get(self.chunk_addr(pos))
    }

    pub fn get_mut(&mut self, pos: &ChunkPos) -> Option<&mut Chunk> {
        self.chunks.get_mut(self.chunk_addr(pos))
    }

    pub fn push_front(&mut self, chunk: Chunk) {
        self.chunks.push_front(chunk);
        self.base -= 1;
    }

    pub fn push_back(&mut self, chunk: Chunk) {
        self.chunks.push_back(chunk);
    }
}
