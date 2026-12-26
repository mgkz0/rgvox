#version 450

layout(location = 0) in vec3 pos;
layout(location = 1) in uint material_id;
layout(location = 2) in vec2 uv;

layout(location = 0) flat out uint frag_material_id;
layout(location = 1) out vec2 frag_uv;

layout(set = 0, binding = 0) uniform ObjectUBO {
	mat4 model;
} obj_ubo;

layout(set = 1, binding = 0) uniform CameraUBO {
	mat4 view;
    	mat4 proj;
} cam_ubo;

void main() {
	gl_Position = cam_ubo.proj * cam_ubo.view * obj_ubo.model * vec4(pos, 1.0);
	frag_material_id = material_id;
	frag_uv = uv;
}
