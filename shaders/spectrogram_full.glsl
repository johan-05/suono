#version 430

in vec2 fragTexCoord;

layout(binding = 1) buffer FFT_buffer {
    float fft_buffer[];
};

uniform vec2 Tex_dim;
uniform int should_glow;
uniform int sample_count;
uniform float line_width;
uniform float gain;
uniform sampler2D tex;

out vec4 finalColor;

float opacity() {
    float sc = float(sample_count);
    int subline_idx = int(sc * fragTexCoord[0]);
    vec2 p = vec2(fragTexCoord.x * Tex_dim.x, (1 - fragTexCoord.y) * Tex_dim.y);

    float t = (sc * p.x - Tex_dim.x * subline_idx) / Tex_dim.x;
    float a_height = gain * fft_buffer[subline_idx] * Tex_dim.y;
    float b_height = gain * fft_buffer[subline_idx + 1] * Tex_dim.y;
    float above_point = a_height + t * (b_height - a_height);

    if (p.y < above_point) {
        return 1.0;
    }

    float lowest_distance = 676767.0;
    for (int i = subline_idx - 2; i < subline_idx + 2 && i < sc - 1; ++i) {
        vec2 a = vec2(i * Tex_dim.x / sc, gain * fft_buffer[i] * Tex_dim.y);
        vec2 b = vec2((i + 1) * Tex_dim.x / sc, gain * fft_buffer[i + 1] * Tex_dim.y);

        vec2 ab = b - a;
        vec2 ap = p - a;
        vec2 bp = p - b;

        float t = dot(ab, ap) / dot(ab, ab);
        if (0 < t && t < 1) {
            float distance = length(p - a - t * ab);
            if (distance < lowest_distance) {
                lowest_distance = distance;
            }
        } else {
            float min_dist = min(length(ap), length(bp));
            if (min_dist < lowest_distance) {
                lowest_distance = min_dist;
            }
        }
    }

    float sigma = 20.0;
    if (should_glow != 1) {
        sigma = 0.0;
    }

    if (lowest_distance <= line_width) {
        return 1.0;
    }

    float x = lowest_distance - line_width;
    float glow_factor = 0.20 * exp(-(x * x) / (2 * sigma * sigma));

    return clamp(glow_factor, 0, 1.0);
}

void main() {
    float alpha = opacity();
    vec4 color = texture(tex, fragTexCoord);
    finalColor = vec4(color.xyz, alpha);
}
