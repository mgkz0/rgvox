use std::sync::Arc;

use glam::Vec3;

use crate::objects::{GO, ObjectId, camera::Camera, mesh::Mesh};
use crate::physics::collision::Collider;

pub enum MovementDir {
    Forward,
    Backward,
    Right,
    Left,
    Up,
    Down,
}

pub enum ViewMode {
    FirstPerson,
    ThirdPerson,
}

const THIRDP_VIEW_Y_SCALE: f32 = 1.5;

pub const DEFAULT_PLAYER_SPEED: f32 = 1.0;
pub const DEFAULT_PLAYER_ROT: Vec3 = Vec3::new(0.0, 0.0_f32.to_radians(), 0.0);
pub const DEFAULT_PLAYER_RUN_MODIF: f32 = 3.0;

pub struct Player {
    pub pos: Vec3,
    pub rot: Vec3,
    is_running: bool,
    pub camera: Camera,
    run_modif: f32,
    height: f32,
    pub collider: Collider,
    viewmode: ViewMode,

    pub speed: f32,
    pub velocity: Vec3,
    pub on_ground: bool,
}

impl Player {
    pub fn new(
        pos: Vec3,
        rot: Vec3,
        height: f32,
        speed: f32,
        run_modif: f32,
        collider: Collider,
        viewmode: ViewMode,
    ) -> Self {
        let camera = Camera::new(pos, rot);
        Self {
            pos,
            rot,
            is_running: false,
            camera,
            speed,
            run_modif,
            height,
            collider,
            viewmode,
            on_ground: false,
            velocity: Vec3::ZERO,
        }
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_y, cos_y) = self.rot.y.sin_cos();
        let (sin_x, cos_x) = self.rot.x.sin_cos();
        Vec3::new(sin_y * cos_x, sin_x, cos_y * cos_x).normalize()
    }

    pub fn right(&self) -> Vec3 {
        Vec3::Y.cross(self.forward()).normalize()
    }

    pub fn up(&self) -> Vec3 {
        self.forward().cross(self.right()).normalize()
    }

    fn mv_camera(&mut self) {
        match self.viewmode {
            ViewMode::FirstPerson => {
                let mut pos = self.pos;
                pos.y += self.height;
                self.camera.pos = pos;
            }
            ViewMode::ThirdPerson => {
                let (sin_y, cos_y) = self.rot.y.sin_cos();
                let mut pos = self.pos;
                pos.y += self.height * THIRDP_VIEW_Y_SCALE;
                pos.x -= sin_y * self.height;
                pos.z -= cos_y * self.height;
                self.camera.pos = pos;
            }
        }
    }

    pub fn mv(&mut self, dir: MovementDir, dt: f32) {
        let mut direction = Vec3::ZERO;
        match dir {
            MovementDir::Forward => direction += self.forward(),
            MovementDir::Backward => direction -= self.forward(),
            MovementDir::Right => direction += self.right(),
            MovementDir::Left => direction -= self.right(),
            _ => return,
        }
        self.velocity.x = direction.x * self.speed;
        self.velocity.z = direction.z * self.speed;
        self.pos += self.velocity * dt;
        self.mv_camera();
    }

    pub fn switch_running(&mut self) {
        if self.is_running {
            self.speed /= self.run_modif;
            self.is_running = false;
        } else {
            self.speed *= self.run_modif;
            self.is_running = true;
        }
    }

    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.camera.rotate(dx, dy);
        self.rot.y += dx * self.camera.sens;
    }

    pub fn to_game_object(&self) -> GO {
        GO::new(
            Arc::new(Mesh::new(Vec::new(), Some(Vec::new()))),
            self.pos,
            self.rot,
            Vec3::ONE,
            None,
            ObjectId::Player(1),
        ) // TODO - later add Mesh to player, and make individual ids for different players.
    }
}
