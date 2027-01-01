use std::sync::Arc;

use crate::world::{
    CHUNK_X_Z, CHUNK_Y, DENSITY_Y,
    chunks::{
        Chunk,
        pos::{ChunkPos, LocalPos},
    },
};
use glam::Vec3;
use noise::{NoiseFn, Perlin};

pub fn generate_density(world_y: f32, surface_y: f32) -> i8 {
    let value = surface_y - world_y;
    (value * 8.0).round().clamp(-127.0, 127.0) as i8
}

pub fn flat_chunk(y: i32, surface_y: i32) -> Chunk {
    let mut chunk = Chunk::new();
    let density_cells = Arc::make_mut(&mut chunk.density_cells);
    let density_points = Arc::make_mut(&mut chunk.density_points);
    for (addr, d) in density_points.iter_mut().enumerate() {
        let loc_pos = LocalPos::from_addr(addr, true);
        let world_y = y as f32 * DENSITY_Y as f32 + loc_pos.y as f32;
        let val = generate_density(world_y, surface_y as f32);
        *d = val;
    }
    chunk.mesh = Chunk::build_chunk_mesh(density_points, density_cells);
    chunk
}

pub fn get_height(n: &Perlin, pos: &Vec3) -> f32 {
    let x = pos.x as f64;
    let z = pos.z as f64;

    let large = n.get([x * 0.003, z * 0.003]);
    let medium = n.get([x * 0.015, z * 0.015]);
    let small = n.get([x * 0.06, z * 0.06]);

    let height = 50.0 + large * 35.0 + medium * 10.0 + small * 3.0;
    height as f32
}

pub fn generate(n: &Perlin, chunk_pos: &ChunkPos) -> Chunk {
    let mut chunk = Chunk::new();
    let density_points = Arc::make_mut(&mut chunk.density_points);
    let density_cells = Arc::make_mut(&mut chunk.density_cells);
    for (addr, point) in density_points.iter_mut().enumerate() {
        let pos = LocalPos::from_addr(addr, true);
        let w_pos = pos.to_world_pos(chunk_pos);
        let height = get_height(n, &w_pos);
        let density = generate_density(w_pos.y, height as f32);
        *point = density;
        if pos.x < CHUNK_X_Z && pos.y < CHUNK_Y && pos.z < CHUNK_X_Z {
            let cell_addr = (pos.y * CHUNK_X_Z * CHUNK_X_Z + pos.z * CHUNK_X_Z + pos.x) as usize;

            density_cells[cell_addr] = if w_pos.y >= height - 2.0 {
                0
            } else if w_pos.y >= height - 5.0 {
                1
            } else {
                2
            };
        }
    }
    chunk.mesh = Chunk::build_chunk_mesh(density_points, density_cells);
    chunk
}
