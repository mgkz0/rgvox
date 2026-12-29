use std::sync::Arc;

use crate::objects::mesh::Mesh;
use crate::world::chunks::pos::ChunkPos;
use crate::world::worldgen::{flat_chunk, generate};
use crate::world::*;

pub enum ChunkTask {
    BuildMesh {
        pos: ChunkPos,
        density_points: Arc<[i8; DENSITY_SIZE]>,
        density_cells: Arc<[u16; CHUNK_SIZE]>,
        revision: u64,
    },
    Generation {
        world_type: WorldType,
        perlin: Perlin,
        pos: ChunkPos,
    },
    Stop,
}

impl ChunkTask {
    pub fn execute(self) -> ChunkTaskRes {
        match self {
            Self::BuildMesh {
                pos,
                density_points,
                density_cells,
                revision,
            } => {
                let mesh = Chunk::build_chunk_mesh(&density_points, &density_cells);
                ChunkTaskRes::BuildMesh {
                    pos,
                    mesh,
                    revision: revision + 1,
                }
            }
            Self::Generation {
                pos,
                world_type,
                perlin,
            } => {
                let chunk = match world_type {
                    WorldType::Flat(surface_y) => flat_chunk(pos.y, surface_y),
                    WorldType::Classic => generate(&perlin, &pos),
                };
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
