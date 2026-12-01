#version 430

in vec2 fragTexCoord;

layout(binding = 0) buffer AudioBuffer {
    float audio_data[];
};

uniform vec2 Tex_dim;
uniform int should_glow;
uniform int sample_count;
uniform int timeline_length;
uniform float line_width;
uniform float gain;
uniform sampler2D tex;

out vec4 finalColor;

float opacity() {
    float dot_r = line_width;

    int subline_idx = int(256.0 * fragTexCoord.x);
    vec2 p = vec2(fragTexCoord.x * Tex_dim.x, fragTexCoord.y * Tex_dim.y);

    float dx = p.x - Tex_dim.x * (subline_idx + 0.5) / 256.0;
    float dy = p.y - Tex_dim.y * (gain * audio_data[8 * subline_idx] + 0.5);
    bool frag_in_dot_1 = sqrt(dx * dx + dy * dy) < dot_r;

    dx = p.x - Tex_dim.x * (subline_idx + 1.5) / 256.0;
    dy = p.y - Tex_dim.y * (gain * audio_data[8 * (subline_idx + 1)] + 0.5);
    bool frag_in_dot_2 = sqrt(dx * dx + dy * dy) < dot_r;

    dx = p.x - Tex_dim.x * (subline_idx - 0.5) / 256.0;
    dy = p.y - Tex_dim.y * (gain * audio_data[8 * (subline_idx - 1)] + 0.5);
    bool frag_in_dot_3 = sqrt(dx * dx + dy * dy) < dot_r;

    bool frag_within_dot = frag_in_dot_1 || frag_in_dot_2 || frag_in_dot_3;

    if (frag_within_dot) {
        return 1.0;
    } else {
        return 0.0;
    }
}

void main() {
    float alpha = opacity();
    vec4 color = texture(tex, fragTexCoord);
    finalColor = vec4(color.xyz, alpha);
}
