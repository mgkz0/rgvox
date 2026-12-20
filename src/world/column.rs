use std::collections::HashMap;

use crate::world::chunk::Chunk;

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
