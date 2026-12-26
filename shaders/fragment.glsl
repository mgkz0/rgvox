#version 450

layout(location = 0) in vec3 frag_color;
layout(location = 0) out vec4 out_color;
layout(set = 2, binding = 0) uniform sampler2DArray textures;

void main() {
	out_color = vec4(frag_color, 0.0);
} 
