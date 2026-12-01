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
    float dot_d = line_width * Tex_dim.y / 230;

    int subline_idx = int(256.0 * fragTexCoord.x);
    vec2 p = vec2(fragTexCoord.x * Tex_dim.x, fragTexCoord.y * Tex_dim.y);
    float line_pos_x = Tex_dim.x * (subline_idx + 0.5) / 256.0;

    float frag_y = fragTexCoord.y - 0.5;
    float wf_sample = gain * audio_data[8 * subline_idx];
    bool frag_within_range = 0 < frag_y / wf_sample && frag_y / wf_sample < 1;

    float dx = p.x - line_pos_x;
    float dy = min(mod(p.y, dot_d), dot_d - mod(p.y, dot_d));
    bool frag_within_dot = sqrt(dx * dx + dy * dy) < dot_r;
    if (frag_within_range && frag_within_dot) {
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
