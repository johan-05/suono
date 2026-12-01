#version 430

in vec2 fragTexCoord;

layout(binding = 3) buffer Audio_history {
    float audio_history[];
};

uniform vec2 Tex_dim;
uniform int should_glow;
uniform int sample_count;
uniform int timeline_length;
uniform int timeline_offset;
uniform float line_width;
uniform float gain;
uniform sampler2D tex;

out vec4 finalColor;

float opacity() {
    float tl = float(timeline_length);
    float offset_fraction = timeline_offset / tl;

    vec2 p = vec2((fragTexCoord.x + offset_fraction) * Tex_dim.x, 2 * abs(0.5 - fragTexCoord.y) * Tex_dim.y);
    int subline_idx = int(tl * fragTexCoord.x + timeline_offset);

    if (offset_fraction + fragTexCoord.x >= 1.0) {
        p[0] -= Tex_dim.x;
        subline_idx -= int(tl);
    }

    float height = gain * audio_history[subline_idx] * Tex_dim.y;

    if (p.y < height) {
        return 1.0;
    } else {
        return 0.0;
    }
    float lowest_distance = 676767.0;
    for (int i = subline_idx - 2; i < subline_idx + 2; ++i) {
        vec2 a = vec2(i * Tex_dim.x / tl, gain * audio_history[i] * Tex_dim.y);
        vec2 b = vec2((i + 1) * Tex_dim.x / tl, gain * audio_history[i + timeline_offset + 1] * Tex_dim.y);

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

    float sigma = 50.0;
    if (should_glow != 1) {
        sigma = 0.0;
    }

    if (lowest_distance <= line_width) {
        return 1.0;
    }

    float x = lowest_distance - line_width;
    float glow_factor = 0.25 * exp(-(x * x) / (2 * pow(sigma, 2)));

    return clamp(glow_factor, 0, 1.0);
}

void main() {
    float alpha = opacity();
    vec4 color = texture(tex, fragTexCoord);
    finalColor = vec4(color.xyz, alpha);
}
