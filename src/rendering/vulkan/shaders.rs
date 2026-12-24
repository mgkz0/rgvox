pub mod vs {
    vulkano_shaders::shader! {
        ty: "vertex",
        path: "shaders/vert_ubo.glsl"
    }
}

pub mod fs {
    vulkano_shaders::shader! {
        ty: "fragment",
        path: "shaders/fragment.glsl",
    }
}
