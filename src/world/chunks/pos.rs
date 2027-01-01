use glam::Vec3;

use crate::world::*;

fn morton_encode(v: i32) -> u64 {
    let mut v = v as u64;
    v = (v | (v << 16)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v << 8)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v << 4)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v << 2)) & 0x3333_3333_3333_3333;
    v = (v | (v << 1)) & 0x5555_5555_5555_5555;
    v
}

fn morton_decode(v: u64) -> i32 {
    let mut v = v & 0x5555_5555_5555_5555;
    v = (v | (v >> 1)) & 0x3333_3333_3333_3333;
    v = (v | (v >> 2)) & 0x0F0F_0F0F_0F0F_0F0F;
    v = (v | (v >> 4)) & 0x00FF_00FF_00FF_00FF;
    v = (v | (v >> 8)) & 0x0000_FFFF_0000_FFFF;
    v = (v | (v >> 16)) & 0x0000_0000_FFFF_FFFF;
    v as i32
}

pub fn triangle_local_to_world(triangle: &[LocalPos; 3], chunk_pos: &ChunkPos) -> [Vec3; 3] {
    [
        triangle[0].to_world_pos(chunk_pos),
        triangle[1].to_world_pos(chunk_pos),
        triangle[2].to_world_pos(chunk_pos),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
    pub fn from_world_pos(pos: &Vec3) -> Self {
        let i_pos = pos.floor().as_ivec3();
        let x = i_pos.x.div_euclid(CHUNK_X_Z as i32);
        let z = i_pos.z.div_euclid(CHUNK_X_Z as i32);
        let y = i_pos.y.div_euclid(CHUNK_Y as i32);
        Self::new(x, y, z)
    }

    pub fn column_addr(&self) -> u64 {
        morton_encode(self.x) | morton_encode(self.z) << 1
    }

    pub fn from_column_addr(addr: u64, y: i32) -> Self {
        let x = morton_decode(addr);
        let z = morton_decode(addr >> 1);
        Self::new(x, y, z)
    }

    pub fn neighboors_x_z(&self) -> [ChunkPos; 4] {
        let (x, y, z) = (self.x, self.y, self.z);
        [
            ChunkPos::new(x + 1, y, z),
            ChunkPos::new(x - 1, y, z),
            ChunkPos::new(x, y, z + 1),
            ChunkPos::new(x, y, z - 1),
        ]
    }

    pub fn neighbors_y(&self) -> [ChunkPos; 2] {
        [
            ChunkPos::new(self.x, self.y - 1, self.z),
            ChunkPos::new(self.x, self.y + 1, self.z),
        ]
    }

    pub fn to_vec3(&self) -> Vec3 {
        Vec3::new(
            (self.x * CHUNK_X_Z as i32) as f32,
            (self.y * CHUNK_Y as i32) as f32,
            (self.z * CHUNK_X_Z as i32) as f32,
        )
    }
}

#[derive(Clone, Copy)]
pub struct LocalPos {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl LocalPos {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        assert!(
            x >= 0.0 && y >= 0.0 && z >= 0.0,
            "One of LocalPos values less than zero"
        );
        assert!(
            x <= CHUNK_X_Z as f32 && y <= CHUNK_Y as f32 && z <= CHUNK_X_Z as f32,
            "LocalPos out of chunk bounds: x={}, y={}, z={}",
            x,
            y,
            z
        );
        Self { x, y, z }
    }

    fn addr(&self, max_x_z: u32) -> usize {
        (self.y as u32 * max_x_z * max_x_z + self.z as u32 * max_x_z + self.x as u32) as usize
    }

    pub fn block_addr(&self) -> usize {
        self.addr(CHUNK_X_Z)
    }

    pub fn density_addr(&self) -> usize {
        self.addr(DENSITY_X_Z)
    }

    fn from_addr(addr: usize, max_x_z: u32) -> Self {
        let addr = addr as u32;
        let y = addr / (max_x_z * max_x_z);
        let x = addr % max_x_z;
        let z = (addr / max_x_z) % max_x_z;
        Self::new(x as f32, y as f32, z as f32)
    }

    pub fn from_density_addr(addr: usize) -> Self {
        Self::from_addr(addr, DENSITY_X_Z)
    }

    pub fn from_block_addr(addr: usize) -> Self {
        Self::from_addr(addr, CHUNK_X_Z)
    }

    pub fn from_world_pos(pos: &Vec3, chunk_pos: &ChunkPos) -> Self {
        let x = pos.x.floor() - chunk_pos.x as f32 * CHUNK_X_Z as f32;
        let z = pos.z.floor() - chunk_pos.z as f32 * CHUNK_X_Z as f32;
        let y = pos.y.floor() - chunk_pos.y as f32 * CHUNK_Y as f32;
        Self::new(x, y, z)
    }

    fn check_chunk_bound(v: u32, size: u32) -> i32 {
        if v.abs_diff(size) <= LAZY_BLOCKS_NEAR_CHUNK_BOUND {
            return 1;
        } else if v.abs_diff(0) <= LAZY_BLOCKS_NEAR_CHUNK_BOUND {
            return -1;
        } else {
            return 0;
        }
    }

    pub fn near_chunk_bounds(&self) -> (i32, i32, i32) {
        (
            Self::check_chunk_bound(self.x as u32, CHUNK_X_Z),
            Self::check_chunk_bound(self.y as u32, CHUNK_Y),
            Self::check_chunk_bound(self.z as u32, CHUNK_X_Z),
        )
    }

    pub fn to_world_pos(&self, chunk_pos: &ChunkPos) -> Vec3 {
        Vec3::new(
            self.x + chunk_pos.x as f32 * CHUNK_X_Z as f32,
            self.y + chunk_pos.y as f32 * CHUNK_Y as f32,
            self.z + chunk_pos.z as f32 * CHUNK_X_Z as f32,
        )
    }

    pub fn to_vec3(&self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32)
    }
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

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use crate::world::{
        DENSITY_X_Z, DENSITY_Y,
        chunks::pos::{ChunkPos, LocalPos, get_density_point_chunk_poses},
    };
    // (world_pos, chunk_pos, local_pos)
    fn get_test_poses() -> [(Vec3, ChunkPos, LocalPos); 4] {
        [
            (
                Vec3::new(15.6, 6.3, 46.2),
                ChunkPos::new(0, 0, 2),
                LocalPos::new(15.0, 6.0, 14.0),
            ),
            (
                Vec3::new(-76.4, 100.1, 0.0),
                ChunkPos::new(-5, 0, 0),
                LocalPos::new(3.0, 100.0, 0.0),
            ),
            (
                Vec3::new(-33.0, 10.0, -66.4),
                ChunkPos::new(-3, 0, -5),
                LocalPos::new(15.0, 10.0, 13.0),
            ),
            (
                Vec3::new(0.111, 0.111, 0.111),
                ChunkPos::new(0, 0, 0),
                LocalPos::new(0.0, 0.0, 0.0),
            ),
        ]
    }

    #[test]
    fn test_world_to_chunk_and_block_pos() {
        let poses = get_test_poses();
        for (w_pos, c_test, l_test) in &poses {
            let c_pos = ChunkPos::from_world_pos(w_pos);
            let l_pos = LocalPos::from_world_pos(w_pos, &c_pos);
            assert!(
                c_pos.x == c_test.x && c_pos.y == c_test.y && c_pos.z == c_test.z,
                "chunk_pos: {}, {}, {}",
                c_pos.x,
                c_pos.y,
                c_pos.z
            );
            assert!(
                l_pos.x == l_test.x && l_pos.y == l_test.y && l_pos.z == l_test.z,
                "local_pos: {}, {}, {}",
                l_pos.x,
                l_pos.y,
                l_pos.z
            );
        }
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
            let c_poses = get_density_point_chunk_poses(*pos);
            assert!(
                c_poses.len() == *pred,
                "case #: {}, len: {}",
                i,
                c_poses.len()
            );
        }
    }

    #[test]
    fn local_pos_valid_coordinates() {
        let valid_positions = [
            LocalPos::new(0.0, 0.0, 0.0),
            LocalPos::new(15.0, 256.0, 15.0),
            LocalPos::new(4.0, 100.0, 12.0),
            LocalPos::new(0.5, 100.5, 15.9),
        ];

        for pos in valid_positions {
            assert!(
                (0.0..DENSITY_X_Z as f32).contains(&pos.x)
                    && (0.0..DENSITY_Y as f32).contains(&pos.y)
                    && (0.0..DENSITY_X_Z as f32).contains(&pos.z)
            );
        }
    }

    #[test]
    #[should_panic]
    fn local_pos_invalid_coordinates() {
        LocalPos::new(16.4, 0.0, 0.0);
        LocalPos::new(0.0, 256.0, 0.0);
        LocalPos::new(0.0, 0.0, 16.0);
        LocalPos::new(-1.0, 0.0, 0.0);
    }
}
