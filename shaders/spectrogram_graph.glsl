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
    int subline_idx = int(floor(sc * fragTexCoord[0]));
    vec2 p = vec2(fragTexCoord.x * Tex_dim[0], (1 - fragTexCoord.y) * Tex_dim[1]);

    float lowest_distance = 676767.0;
    for (int i = subline_idx - 5; i < subline_idx + 5 && i < sc - 1; ++i) {
        vec2 a = vec2(i * Tex_dim[0] / sc, gain * fft_buffer[i] * Tex_dim[1]);
        vec2 b = vec2((i + 1) * Tex_dim[0] / sc, gain * fft_buffer[i + 1] * Tex_dim[1]);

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

    if (lowest_distance <= line_width) {
        return 1.0;
    }

    //  Gaussian blur
    float sigma = 12.0;
    if (should_glow != 1) {
        sigma = 0.0;
    }

    float x = lowest_distance - line_width;
    float glow_factor = 0.2 * exp(-(x * x) / (2 * sigma * sigma));

    return clamp(glow_factor, 0, 1.0);
}

void main() {
    float alpha = opacity();
    vec4 color = texture(tex, fragTexCoord);
    finalColor = vec4(color.xyz, alpha);
}
