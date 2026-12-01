#version 430

in vec2 fragTexCoord;

layout(binding = 0) buffer AudioBuffer {
    float audio_data[];
};

layout(binding = 2) buffer ColorBuffer {
    float colors[]; // stored as a float array of [r1, g1, b1, a1, r2, g2, b2, a2 ...]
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
    int subline_idx = int(256.0 * fragTexCoord.x);
    vec2 p = vec2(fragTexCoord.x * Tex_dim.x, fragTexCoord.y * Tex_dim[1]);

    float line_pos_x = Tex_dim.x * (subline_idx + 0.5) / 256.0;
    float frag_y = fragTexCoord.y - 0.5;
    float wf_sample = gain * audio_data[8 * subline_idx];

    bool frag_within_line = abs(p.x - line_pos_x) < line_width / 2;
    bool frag_within_range = 0 < frag_y / wf_sample && frag_y / wf_sample < 1;

    if (frag_within_line && frag_within_range) {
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
