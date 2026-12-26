use glam::Vec3;
use vulkano::{buffer::BufferContents, pipeline::graphics::vertex_input::Vertex};

#[derive(BufferContents, Vertex, Clone, Copy)]
#[repr(C)]
pub struct V {
    #[format(R32G32B32_SFLOAT)]
    pos: [f32; 3],

    #[format(R32G32_SFLOAT)]
    uv: [f32; 2],

    #[format(R32_UINT)]
    material_id: u32,
}

impl V {
    pub fn new(pos: Vec3, material_id: u16, uv: [f32; 2]) -> Self {
        Self {
            pos: pos.to_array(),
            material_id: material_id as u32,
            uv,
        }
    }

    pub fn pos(&self) -> Vec3 {
        Vec3::from_array(self.pos)
    }
}

#[derive(Clone)]
pub struct Mesh {
    pub vertices: Vec<V>,
    pub indices: Option<Vec<u32>>,
    pub max: Vec3,
    pub min: Vec3,
    pub center: Vec3,
    pub radius: f32,
}

impl Mesh {
    pub fn new(vertices: Vec<V>, indices: Option<Vec<u32>>) -> Self {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);

        for v in &vertices {
            let pos = v.pos();

            min = min.min(pos);
            max = max.max(pos);
        }

        let center = (min + max) * 0.5;
        let radius = (max - min).length() * 0.5;
        Self {
            vertices,
            indices,
            max,
            min,
            center,
            radius,
        }
    }
}
