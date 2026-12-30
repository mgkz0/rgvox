use std::sync::Arc;

use glam::{EulerRot, Quat, Vec3};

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

pub const THIRDP_VIEW_Y_SCALE: f32 = 1.5;
pub const DEFAULT_PLAYER_SPEED: f32 = 0.5;
pub const DEFAULT_PLAYER_ROT: Vec3 = Vec3::new(0.0, 0.0_f32.to_radians(), 0.0);
pub const DEFAULT_PLAYER_RUN_MODIF: f32 = 1.5;
pub const JUMP_SPEED: f32 = 5.0;

pub struct Player {
    pub pos: Vec3,
    pub rot: Vec3,
    is_running: bool,
    pub camera: Camera,
    run_modif: f32,
    height: f32,
    pub collider: Collider,
    viewmode: ViewMode,

    pub jump_speed: f32,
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
            jump_speed: JUMP_SPEED,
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

    pub fn mv_camera(&mut self) {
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

    pub fn dir_vec(&self, dir: MovementDir) -> Vec3 {
        let dir_vec = match dir {
            MovementDir::Forward => self.forward(),
            MovementDir::Backward => -self.forward(),
            MovementDir::Right => self.right(),
            MovementDir::Left => -self.right(),
            MovementDir::Up => self.up(),
            MovementDir::Down => -self.up(),
        };
        dir_vec
    }

    pub fn mv(&mut self, dir: MovementDir) {
        let direction = self.dir_vec(dir);
        self.velocity.x = direction.x * self.speed;
        self.velocity.z = direction.z * self.speed;
        self.mv_camera();
    }

    pub fn stop(&mut self) {
        self.velocity.x = 0.0;
        self.velocity.z = 0.0;
    }

    pub fn jump(&mut self) {
        if self.on_ground {
            self.velocity.y = self.jump_speed;
            self.on_ground = false;
            self.mv_camera();
        }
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

    pub fn rayview(&self) -> (Vec3, Vec3) {
        let rot = Quat::from_euler(
            EulerRot::YXZ,
            self.camera.rot.y,
            self.camera.rot.x,
            self.camera.rot.z,
        );
        (self.camera.pos, (rot * Vec3::NEG_Z).normalize())
    }
}
