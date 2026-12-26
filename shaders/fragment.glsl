#version 450

layout(location = 0) flat in uint frag_material_id;
layout(location = 1) in vec2 frag_uv;

layout(location = 0) out vec4 out_color;

layout(set = 2, binding = 0) uniform sampler2DArray textures;

void main() {
	out_color = texture(textures, vec3(frag_uv, float(frag_material_id)));
}
