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

struct Collision {
    normal: Vec3,
    contact_point: Vec3,
}

pub fn inside_polygon(point: Vec3, vertices: &[Vec3], normal: Vec3) -> bool {
    for i in 0..vertices.len() {
        let current = vertices[i];
        let next = vertices[(i + 1) % vertices.len()];

        let c = (next - current).cross(point - current).dot(normal);
        if c < 0.0 {
            return false;
        };
    }
    true
}

fn closest_point_on_edge(p: Vec3, c: Vec3, d: Vec3) -> Vec3 {
    let v = d - c;
    let t = ((p - c).dot(v) / v.dot(v)).clamp(0.0, 1.0);
    c + v * t
}

pub fn closest_polygon_edges_point(point: Vec3, vertices: &[Vec3]) -> (Vec3, f32) {
    let mut closest = vertices[0];
    let mut min_distance = f32::MAX;
    for i in 0..vertices.len() {
        let current = vertices[i];
        let next = vertices[(i + 1) % vertices.len()];

        let edge_point = closest_point_on_edge(point, current, next);
        let distance = (point - edge_point).length_squared();

        if distance < min_distance {
            min_distance = distance;
            closest = edge_point;
        };
    }
    (closest, min_distance)
}

pub fn closest_polygon_point(point: Vec3, vertices: &[Vec3], normal: Vec3) -> (Vec3, f32) {
    let proj = point - normal * (point - vertices[0]).dot(normal);
    if inside_polygon(proj, vertices, normal) {
        let distance = (point - proj).length_squared();
        (proj, distance)
    } else {
        closest_polygon_edges_point(point, vertices)
    }
}

pub fn capsule_triangle_instesects(
    a: Vec3,
    b: Vec3,
    radius: f32,
    triangle: [Vec3; 3],
) -> Option<Collision> {
    let (t0, t1, t2) = (triangle[0], triangle[1], triangle[2]);
    let normal = (t1 - t0).cross(t2 - t0).normalize();

    let da = (a - t0).dot(normal);
    let db = (b - t0).dot(normal);

    let t = da / (da - db);
    let p = a + (b - a) * t;

    if t >= 0.0 && t <= 1.0 {
        if inside_polygon(p, &triangle, normal) {
            if da >= 0.0 {
                normal = -normal;
            }
            Some(Collision {
                normal,
                contact_point: p,
            })
        } else {
            return None;
        };
    } else {
        let mut candidates: Vec<(Vec3, Vec3, f32)> = Vec::new();

        let (closest_a, dist_a) = closest_polygon_point(a, &triangle, normal);
        let (closest_b, dist_b) = closest_polygon_point(b, &triangle, normal);
        candidates.push((a, closest_a, dist_a));
        candidates.push((b, closest_b, dist_b));
    };
}
