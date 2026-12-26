#version 450

layout(location = 0) in vec3 pos;
layout(location = 1) in uint material_id;

layout(location = 0) out vec3 frag_color;

layout(set = 0, binding = 0) uniform ObjectUBO {
	mat4 model;
} obj_ubo;

layout(set = 1, binding = 0) uniform CameraUBO {
	mat4 view;
	mat4 proj;
} cam_ubo;

void main() {
	gl_Position = cam_ubo.proj * cam_ubo.view * obj_ubo.model * vec4(pos, 1.0);
    	frag_color = color;
} 
