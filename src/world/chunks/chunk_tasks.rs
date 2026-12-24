use std::sync::Arc;

use crate::objects::mesh::Mesh;
use crate::world::chunks::pos::ChunkPos;
use crate::world::*;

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
