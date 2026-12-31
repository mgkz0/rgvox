pub mod chunks;
pub mod marching_cube_tables;
pub mod threads;
pub mod worldgen;

use std::{
    array,
    collections::{HashMap, HashSet},
    sync::Arc,
};

use glam::{IVec3, Vec3};
use noise::Perlin;

use crate::{
    objects::{GO, ObjectId, block::Block, player::Player},
    physics::{
        GRAVITY,
        collision::{Collider, Collision, capsule_triangle_instesects, closest_polygon_point},
    },
    world::{
        chunks::{
            Chunk, Column,
            chunk_tasks::{ChunkTask, ChunkTaskRes},
            pos::{ChunkPos, LocalPos},
        },
        threads::ThreadPool,
    },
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

// Other
pub const COLLIDER_CHECK_RAD: i32 = 2;
pub const GROUND_CHECK_RAD: f32 = 0.1;
const GROUND_PEN_TOLERANCE: f32 = 0.05;

// RAYCAST
const RAYCAST_STEP: f32 = 0.25;
const MAX_RAYCAST_DIST: f32 = 3.0;
const DENSITY_MINE_RADIUS: i32 = 1;

#[derive(Clone, Copy)]
pub enum WorldType {
    Classic,
    Flat(i32),
}

#[derive(Clone, Copy)]
pub enum SolidObject {
    Block(Vec3),
    DensityPoint(Vec3),
}

pub struct World {
    pub spawn_pos: Vec3,
    columns: HashMap<u64, Column>,
    prev_pos: Option<ChunkPos>,
    render_horizontal: u32,
    render_vertical: u32,
    thread_pool: ThreadPool,
    perlin: Perlin,
    world_type: WorldType,
}

impl World {
    pub fn new(
        render_horizontal: u32,
        render_vertical: u32,
        spawn_pos: Vec3,
        seed: u32,
        world_type: WorldType,
    ) -> Self {
        Self {
            spawn_pos,
            render_horizontal,
            render_vertical,
            columns: HashMap::new(),
            prev_pos: None,
            thread_pool: ThreadPool::new(),
            perlin: Perlin::new(seed),
            world_type,
        }
    }

    pub fn get_chunk(&self, chunk_pos: &ChunkPos) -> Option<&Chunk> {
        let Some(column) = self.columns.get(&chunk_pos.column_addr()) else {
            return None;
        };
        column.get(&chunk_pos.y)
    }

    pub fn get_mut_chunk(&mut self, chunk_pos: &ChunkPos) -> Option<&mut Chunk> {
        let Some(column) = self.columns.get_mut(&chunk_pos.column_addr()) else {
            return None;
        };
        column.get_mut(&chunk_pos.y)
    }

    pub fn set_chunk(&mut self, chunk_pos: &ChunkPos, chunk: Chunk) {
        let Some(column) = self.columns.get_mut(&chunk_pos.column_addr()) else {
            self.columns
                .insert(chunk_pos.column_addr(), Column::new(chunk_pos.y, chunk));
            return;
        };
        column.insert(chunk_pos.y, chunk);
    }

    pub fn set_block(&mut self, pos: &Vec3, block: &Block) {
        let chunk_pos = ChunkPos::from_world_pos(pos);
        let block_pos = LocalPos::from_world_pos(pos, false);
        let Some(chunk) = self.get_mut_chunk(&chunk_pos) else {
            return;
        };
        chunk.set_block(&block_pos, block);

        let density_points = Arc::clone(&chunk.density_points);
        let density_cells = Arc::clone(&chunk.density_cells);
        let revision = chunk.revision;
        self.thread_pool.push(ChunkTask::BuildMesh {
            pos: chunk_pos,
            density_points,
            density_cells,
            revision,
        })
    }

    fn check_chunk_for_render(&self, column: &Column, pos: ChunkPos, with_creation: bool) {
        match column.get(&pos.y) {
            Some(chunk) => {
                if chunk.is_dirty {
                    self.thread_pool.push(ChunkTask::BuildMesh {
                        pos,
                        density_points: Arc::clone(&chunk.density_points),
                        density_cells: Arc::clone(&chunk.density_cells),
                        revision: chunk.revision,
                    })
                } else {
                    return;
                }
            }
            None => {
                if with_creation {
                    self.thread_pool.push(ChunkTask::Generation {
                        pos,
                        world_type: self.world_type,
                        perlin: self.perlin,
                    });
                } else {
                    return;
                }
            }
        };
    }

    pub fn check_vert_chunks_for_render(&self, column: &Column, start_pos: &ChunkPos) {
        let r = self.render_vertical as i32;
        for dy in -r..=r {
            let pos = ChunkPos::new(start_pos.x, start_pos.y + dy, start_pos.z);
            // for vertical chunks don't create new chunks if didn't exits
            self.check_chunk_for_render(column, pos, false);
        }
    }

    fn check_column_for_renderer(&self, pos: ChunkPos, check_vertical: bool, with_creation: bool) {
        match self.columns.get(&pos.column_addr()) {
            Some(column) => {
                self.check_chunk_for_render(column, pos, with_creation);
                if check_vertical {
                    self.check_vert_chunks_for_render(column, &pos);
                }
            }
            None => {
                self.thread_pool.push(ChunkTask::Generation {
                    pos,
                    world_type: self.world_type,
                    perlin: self.perlin,
                });
            }
        };
    }

    pub fn update_render_chunks(&mut self, start_pos: &ChunkPos, is_lazy: bool) {
        let r = self.render_horizontal as i32;
        for dx in -r..=r {
            for dz in -r..=r {
                let pos = ChunkPos::new(start_pos.x + dx, start_pos.y, start_pos.z + dz);
                self.check_column_for_renderer(pos, true, !is_lazy);
            }
        }
    }

    fn check_near_chunks_poses(&mut self, is_lazy: bool, pos: &ChunkPos, local_pos: &LocalPos) {
        let (near_x, near_y, near_z) = local_pos.near_chunk_bounds();
        // For non-lazy creation - doesn't create new chunks near x & z bounds here - it been created later using
        // classic rendering
        if near_x != 0 && is_lazy {
            let new_pos = ChunkPos::new(pos.x + near_x, pos.y, pos.z);
            self.check_column_for_renderer(new_pos, false, true);
        };
        if near_z != 0 && is_lazy {
            let new_pos = ChunkPos::new(pos.x, pos.y, pos.z + near_z);
            self.check_column_for_renderer(new_pos, false, true);
        };
        // for y check & create every time
        if near_y != 0 {
            let new_pos = ChunkPos::new(pos.x, pos.y + near_y, pos.z);
            self.check_column_for_renderer(new_pos, false, true);
        }
    }

    pub fn handle_threads_chunk_task_results(&mut self) {
        while let Ok(res) = self.thread_pool.results.try_recv() {
            match res {
                ChunkTaskRes::BuildMesh {
                    pos,
                    mesh,
                    revision,
                } => {
                    let Some(chunk) = self.get_mut_chunk(&pos) else {
                        continue;
                    };
                    if chunk.revision < revision {
                        chunk.revision = revision;
                        chunk.mesh = mesh;
                    }
                }
                ChunkTaskRes::Generation { pos, chunk } => {
                    self.set_chunk(&pos, chunk);
                }
                _ => continue,
            }
        }
    }

    pub fn update(&mut self, player: &mut Player, dt: f32) {
        let pos = player.pos;
        //println!("x: {:.2}, y: {:.2}, z: {:.2}", pos.x, pos.y, pos.z);
        self.handle_threads_chunk_task_results();

        self.update_player_state(player, dt);

        let chunk_pos = ChunkPos::from_world_pos(&pos);
        let local_pos = LocalPos::from_world_pos(&pos, false);
        let is_lazy = chunk_pos.y.abs_diff(DEF_VERT_BASE_CHUNK_Y) > ACTIVE_VERT_CHUNKS_COUNT;
        self.check_near_chunks_poses(is_lazy, &chunk_pos, &local_pos);
        if self.prev_pos.is_none() {
            self.update_render_chunks(&chunk_pos, is_lazy);
            self.prev_pos = Some(chunk_pos);
        } else if let Some(prev_pos) = self.prev_pos {
            if prev_pos != chunk_pos {
                self.update_render_chunks(&chunk_pos, is_lazy);
                self.prev_pos = Some(chunk_pos);
            }
        }
    }

    pub fn chunk_to_game_obj(chunk: &Chunk, pos: ChunkPos) -> GO {
        GO::new(
            chunk.mesh.clone(),
            pos.to_vec3(),
            Vec3::ZERO,
            Vec3::ONE,
            Some(chunk.revision),
            ObjectId::Chunk(pos),
        )
    }

    pub fn chunk_objects(&self) -> HashMap<ObjectId, GO> {
        let mut objects = HashMap::new();

        for (addr, column) in &self.columns {
            for (y, chunk) in &column.chunks {
                if chunk.mesh.vertices.is_empty() {
                    continue;
                }
                let pos = ChunkPos::from_column_addr(*addr, *y);
                let go = Self::chunk_to_game_obj(&chunk, pos);
                objects.insert(ObjectId::Chunk(pos), go);
            }
        }
        objects
    }

    pub fn check_player_collision(&self, player: &mut Player) -> Vec<Collision> {
        let Collider::Capsule {
            center_a,
            center_b,
            radius,
        } = &player.collider.model(player.to_game_object())
        else {
            return Vec::new();
        };
        let pos = player.pos.as_ivec3();
        let mut collisions = Vec::new();
        for x in (pos.x - COLLIDER_CHECK_RAD)..(pos.x + COLLIDER_CHECK_RAD + 1) {
            for y in (pos.y - COLLIDER_CHECK_RAD)..(pos.y + COLLIDER_CHECK_RAD + 1) {
                for z in (pos.z - COLLIDER_CHECK_RAD)..(pos.z + COLLIDER_CHECK_RAD + 1) {
                    let world_pos = Vec3::new(x as f32, y as f32, z as f32);
                    let cell_pos = LocalPos::from_world_pos(&world_pos, false);
                    let chunk_pos = ChunkPos::from_world_pos(&world_pos);
                    let Some(chunk) = self.get_chunk(&chunk_pos) else {
                        continue;
                    };
                    let triangles = Chunk::get_density_triangles(&cell_pos, &chunk.density_points);
                    for triangle in triangles {
                        let w_triangle = [
                            World::local_float_to_world_pos(&triangle[0], &chunk_pos, false),
                            World::local_float_to_world_pos(&triangle[1], &chunk_pos, false),
                            World::local_float_to_world_pos(&triangle[2], &chunk_pos, false),
                        ];
                        if let Some(coll) =
                            capsule_triangle_instesects(center_a, center_b, radius, w_triangle)
                        {
                            collisions.push(coll);
                        };
                    }
                }
            }
        }
        return collisions;
    }

    // TODO fix current unstable collision resolving method,add something like capsule sweep, with
    // potential position / movement correction & stable on_ground syncronization.
    pub fn resolve_collision(&self, player: &mut Player, collisions: &[Collision]) {
        for coll in collisions {
            let vn = player.velocity.dot(coll.normal);

            if vn < 0.0 {
                player.velocity -= coll.normal * vn;
            }
        }
    }

    pub fn update_player_state(&self, player: &mut Player, dt: f32) {
        if player.on_ground {
            player.velocity.y = 0.0;
        } else {
            player.velocity.y -= GRAVITY * dt;
        }
        player.mv_camera();

        let collisions = self.check_player_collision(player);

        if !collisions.is_empty() {
            self.resolve_collision(player, &collisions);
        }

        player.on_ground = self.check_player_ground(player);
        player.pos += player.velocity * dt;
        player.mv_camera();
    }

    pub fn check_player_ground(&self, player: &mut Player) -> bool {
        let Collider::Capsule {
            center_a, radius, ..
        } = &player.collider.model(player.to_game_object())
        else {
            return false;
        };

        let pos = player.pos;
        let mut triangles_total = Vec::new();
        for y in (pos.y as i32 - 2)..pos.y as i32 + 3 {
            let world_pos = Vec3::new(pos.x, y as f32, pos.z);
            let cell_pos = LocalPos::from_world_pos(&world_pos, false);
            let chunk_pos = ChunkPos::from_world_pos(&world_pos);
            let Some(chunk) = self.get_chunk(&chunk_pos) else {
                continue;
            };

            let triangles = Chunk::get_density_triangles(&cell_pos, &chunk.density_points);
            for triangle in triangles {
                let w_triangle = [
                    World::local_float_to_world_pos(&triangle[0], &chunk_pos, false),
                    World::local_float_to_world_pos(&triangle[1], &chunk_pos, false),
                    World::local_float_to_world_pos(&triangle[2], &chunk_pos, false),
                ];
                triangles_total.push(w_triangle);
            }
        }
        if triangles_total.is_empty() {
            return false;
        };
        for triangle in triangles_total {
            let (t0, t1, t2) = (triangle[0], triangle[1], triangle[2]);
            let normal = (t1 - t0).cross(t2 - t0).normalize();
            let (_, distance) = closest_polygon_point(center_a, &triangle, normal);

            if distance.sqrt() >= *radius - GROUND_PEN_TOLERANCE
                && distance.sqrt() <= radius + GROUND_CHECK_RAD
                && normal.dot(Vec3::Y) >= 0.7
            {
                return true;
            }
        }
        false
    }

    pub fn local_float_to_world_pos(
        local_pos: &Vec3,
        chunk_pos: &ChunkPos,
        is_density: bool,
    ) -> Vec3 {
        let (max_y, max_x_z) = if is_density {
            (DENSITY_Y, DENSITY_X_Z)
        } else {
            (CHUNK_Y, CHUNK_X_Z)
        };
        Vec3::new(
            local_pos.x + (chunk_pos.x * max_x_z as i32) as f32,
            local_pos.y + (chunk_pos.y * max_y as i32) as f32,
            local_pos.z + (chunk_pos.z * max_x_z as i32) as f32,
        )
    }

    pub fn raycast(&self, player: &mut Player) -> Option<SolidObject> {
        player.mv_camera();
        let (origin, dir) = player.rayview();
        let mut dist = 0.0;
        while dist <= MAX_RAYCAST_DIST {
            let pos = origin + dir * dist;
            let chunk_pos = ChunkPos::from_world_pos(&pos);
            let Some(chunk) = self.get_chunk(&chunk_pos) else {
                return None;
            };
            let local_pos_block = LocalPos::from_world_pos(&pos, false);
            if chunk.blocks[local_pos_block.addr()] != 0 {
                return Some(SolidObject::Block(local_pos_block.to_world_pos(&chunk_pos)));
            };
            let local_pos_density = LocalPos::from_world_chunk_pos(&pos, &chunk_pos, true);
            if chunk.density_points[local_pos_density.addr()] >= 0 {
                return Some(SolidObject::DensityPoint(
                    local_pos_density.to_world_pos(&chunk_pos),
                ));
            };

            dist += RAYCAST_STEP
        }
        None
    }

    pub fn get_density_point_chunk_poses(pos: Vec3) -> Vec<ChunkPos> {
        let mut poses = Vec::new();

        let p = ChunkPos::from_world_pos(&pos);
        let mut xs = Vec::from([p.x]);
        let mut ys = Vec::from([p.y]);
        let mut zs = Vec::from([p.z]);
        if pos.x.rem_euclid(CHUNK_X_Z as f32) == 0.0 {
            xs.push(p.x - 1);
        }
        if pos.y.rem_euclid(CHUNK_Y as f32) == 0.0 {
            ys.push(p.y - 1);
        }
        if pos.z.rem_euclid(CHUNK_X_Z as f32) == 0.0 {
            zs.push(p.z - 1);
        }

        for x in xs {
            for y in &ys {
                for z in &zs {
                    poses.push(ChunkPos::new(x, *y, *z));
                }
            }
        }
        poses
    }

    pub fn mine_density(&mut self, pos: Vec3) {
        let mut rebuild_mesh_chunks: HashMap<ChunkPos, Vec<LocalPos>> = HashMap::new();

        let center_c_poses = Self::get_density_point_chunk_poses(pos);
        for center_c_pos in center_c_poses {
            let Some(chunk) = self.get_chunk(&center_c_pos) else {
                continue;
            };
            let local_pos = LocalPos::from_world_chunk_pos(&pos, &center_c_pos, true);
            if chunk.density_points[local_pos.addr()] >= 0 {
                rebuild_mesh_chunks.insert(center_c_pos, Vec::from([local_pos]));
            };
        }

        let r = DENSITY_MINE_RADIUS;
        for x in -r..=r {
            for y in -r..=r {
                for z in -r..=r {
                    let n_pos = pos + Vec3::new(x as f32, y as f32, z as f32);
                    if n_pos.length() > r as f32 {
                        continue;
                    };
                    let n_chunk_pos = ChunkPos::from_world_pos(&n_pos);
                    let Some(n_chunk) = self.get_chunk(&n_chunk_pos) else {
                        continue;
                    };
                    let n_local_pos = LocalPos::from_world_chunk_pos(&n_pos, &n_chunk_pos, true);
                    if n_chunk.density_points[n_local_pos.addr()] >= 0 {
                        if rebuild_mesh_chunks.contains_key(&n_chunk_pos) {
                            let poses = rebuild_mesh_chunks.get_mut(&n_chunk_pos).unwrap();
                            poses.push(n_local_pos);
                        } else {
                            rebuild_mesh_chunks.insert(n_chunk_pos, Vec::from([n_local_pos]));
                        }
                    }
                }
            }
        }

        let mut tasks = Vec::new();
        for (chunk_pos, local_poses) in rebuild_mesh_chunks.iter_mut() {
            let Some(chunk) = self.get_mut_chunk(&chunk_pos) else {
                return;
            };
            let points = Arc::make_mut(&mut chunk.density_points);
            for p in local_poses {
                let mut val = points[p.addr()] as i32;
                val -= 32;
                points[p.addr()] = val.clamp(-127, 127) as i8;
            }
            tasks.push(ChunkTask::BuildMesh {
                pos: *chunk_pos,
                density_points: Arc::clone(&chunk.density_points),
                density_cells: Arc::clone(&chunk.density_cells),
                revision: chunk.revision,
            })
        }

        for t in tasks {
            self.thread_pool.push(t);
        }
    }

    pub fn object_interact(&mut self, player: &mut Player, is_primary: bool) {
        // TODO - add destroy action for block, & secondary place actions for bloks & density
        let Some(solid_object) = self.raycast(player) else {
            return;
        };

        match solid_object {
            SolidObject::DensityPoint(pos) => {
                if is_primary {
                    self.mine_density(pos);
                };
            }
            SolidObject::Block(_) => {}
        };
    }
}

#[cfg(test)]
mod tests {
    use std::{thread, time::Duration};

    use glam::Vec3;

    use crate::{
        objects::player::{
            DEFAULT_PLAYER_ROT, DEFAULT_PLAYER_RUN_MODIF, DEFAULT_PLAYER_SPEED, Player, ViewMode,
        },
        physics::collision::Collider,
        world::{
            World, WorldType,
            chunks::{Chunk, pos::ChunkPos},
        },
    };

    fn get_test_world() -> World {
        let spawn_pos = Vec3::new(0.0, 100.0, 0.0);
        World::new(5, 2, spawn_pos, 1234, WorldType::Classic)
    }

    fn get_test_player() -> Player {
        let spawn_pos = Vec3::new(0.0, 100.0, 0.0);
        Player::new(
            spawn_pos,
            DEFAULT_PLAYER_ROT,
            1.8,
            DEFAULT_PLAYER_SPEED * 10.0,
            DEFAULT_PLAYER_RUN_MODIF,
            Collider::Capsule {
                center_a: Vec3::Y * 0.35,
                center_b: Vec3::Y * (1.8 - 0.35),
                radius: 0.35,
            },
            ViewMode::FirstPerson,
        )
    }

    #[test]
    fn test_get_density_point_chunk_poses() {
        let predicts: Vec<(Vec3, usize)> = vec![
            (Vec3::new(16.0, 50.0, 10.0), 2),
            (Vec3::new(-16.0, 50.0, 10.0), 2),
            (Vec3::new(16.0, 50.0, 16.0), 4),
            (Vec3::new(-16.0, 50.0, 16.0), 4),
            (Vec3::new(0.0, 50.0, 0.0), 4),
            (Vec3::new(-128.0, 50.0, -64.0), 4),
            (Vec3::new(16.0, 256.0, 16.0), 8),
            (Vec3::new(0.0, 0.0, 0.0), 8),
        ];
        for (i, (pos, pred)) in predicts.iter().enumerate() {
            let c_poses = World::get_density_point_chunk_poses(*pos);
            assert!(
                c_poses.len() == *pred,
                "case #: {}, len: {}",
                i,
                c_poses.len()
            );
        }
    }
}
