use glam::{Mat4, Vec3, camera};

use crate::objects::ubo::CameraUBO;

#[derive(Clone, Copy)]
pub struct Camera {
    pub pos: Vec3,
    pub rot: Vec3,
    pub fov: f32,
    pub near: f32,
    pub far: f32,
    pub sens: f32,
}

impl Camera {
    pub fn new(pos: Vec3, rot: Vec3) -> Self {
        Self {
            pos,
            rot,
            fov: 70.0_f32.to_radians(),
            near: 0.1,
            far: 1000.0,
            sens: 0.004,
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

    pub fn proj_mat(&self, aspect_ratio: f32) -> Mat4 {
        let mut proj =
            camera::lh::proj::vulkan::perspective(self.fov, aspect_ratio, self.near, self.far);
        proj.y_axis.y *= -1.0;
        proj
    }

    pub fn view_mat(&self) -> Mat4 {
        camera::lh::view::look_at_mat4(self.pos, self.pos + self.forward(), self.up())
    }

    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.rot.y += dx * self.sens;
        self.rot.x += dy * self.sens;
        let limit = 89.0_f32.to_radians();
        self.rot.x = self.rot.x.clamp(-limit, limit);
    }

    pub fn to_ubo(&self, aspect_ratio: f32) -> CameraUBO {
        CameraUBO::new(self.view_mat(), self.proj_mat(aspect_ratio))
    }
}
