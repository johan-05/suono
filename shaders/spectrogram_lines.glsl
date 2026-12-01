#version 430

in vec2 fragTexCoord;

layout(binding = 1) buffer FFT_buffer {
    float fft_buffer[];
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
    float sc = float(sample_count);
    int subline_idx = int(sc * fragTexCoord.x);
    vec2 p = vec2(fragTexCoord.x * Tex_dim.x, (1 - fragTexCoord.y) * Tex_dim.y);

    float line_pos_x = Tex_dim.x * (subline_idx + 0.5) / sc;
    float frag_y = (1 - fragTexCoord.y);
    float wf_sample = gain * fft_buffer[subline_idx];

    float dist_from_line = abs(line_pos_x - p.x);
    bool frag_within_range = 0 < frag_y / wf_sample && frag_y / wf_sample < 1;

    if (dist_from_line < line_width / 2 && frag_within_range) {
        return 1.0;
    } else if (frag_within_range) {
        float sigma = 4.0;
        float line_width = 1.5;
        if (should_glow != 1) {
            sigma = 0.0;
        }
        float x = dist_from_line;
        float glow_factor = 0.2 * exp(-(x * x) / (2 * pow(sigma, 2)));

        return clamp(glow_factor, 0, 1.0);
    } else {
        return 0.0;
    }
}

void main() {
    float alpha = opacity();
    vec4 color = texture(tex, fragTexCoord);
    finalColor = vec4(color.xyz, alpha);
}
