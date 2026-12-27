use glam::{Mat4, Vec3};

use crate::objects::GO;

#[derive(Clone, Copy, Debug)]
pub enum Collider {
    AABB {
        min: Vec3,
        max: Vec3,
    },
    Sphere {
        center: Vec3,
        radius: f32,
    },
    Capsule {
        center_a: Vec3,
        center_b: Vec3,
        radius: f32,
    },
    Mesh, // TODO implement Mesh colliders & Implement transform for it.
}

impl Collider {
    fn transform_aabb(min: &Vec3, max: &Vec3, model_mat: Mat4) -> Self {
        let mut t_min = Vec3::splat(f32::INFINITY);
        let mut t_max = Vec3::splat(f32::NEG_INFINITY);

        for x in [min.x, max.x] {
            for y in [min.y, max.y] {
                for z in [min.z, max.z] {
                    let world = model_mat.transform_point3(Vec3::new(x, y, z));

                    t_min = t_min.min(world);
                    t_max = t_max.max(world);
                }
            }
        }
        Self::AABB {
            min: t_min,
            max: t_max,
        }
    }

    fn transform_sphere(center: Vec3, radius: &f32, scale: Vec3, model_mat: Mat4) -> Self {
        let center = model_mat.transform_point3(center);
        let radius = radius * scale.abs().max_element();
        Self::Sphere { center, radius }
    }

    fn transform_capsule(
        radius: &f32,
        center_a: Vec3,
        center_b: Vec3,
        scale: Vec3,
        model_mat: Mat4,
    ) -> Self {
        let radius = radius * scale.abs().max_element();
        let center_a = model_mat.transform_point3(center_a);
        let center_b = model_mat.transform_point3(center_b);
        Self::Capsule {
            radius,
            center_a,
            center_b,
        }
    }

    pub fn model(&self, obj: GO) -> Self {
        match self {
            Self::AABB { min, max } => Self::transform_aabb(&min, &max, obj.model_mat()),
            Self::Sphere { center, radius } => {
                Self::transform_sphere(*center, radius, obj.scale, obj.model_mat())
            }
            Self::Capsule {
                center_a,
                center_b,
                radius,
            } => Self::transform_capsule(radius, *center_a, *center_b, obj.scale, obj.model_mat()),
            _ => self.clone(), // TODO implement Mesh colliders & Implement transform for it.
        }
    }
}
