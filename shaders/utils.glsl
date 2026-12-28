#version 430

// This is kind of a shell for a fragment shader
// it contains usefull concepts that can be modifed

in vec2 fragTexCoord;
out vec4 finalColor;

layout(binding = 0) buffer AudioBuffer {
    float audio_data[];
};

layout(binding = 1) buffer ColorBuffer {
    float colors[]; // stored as a float array of [r1, g1, b1, r2, g2, b2 ...]
};

uniform vec2 Tex_dim;
uniform int Should_glow;
uniform int Color_offset;
uniform int Color_count;

vec3 fade_rgb(int from_idx_i, int to_idx_i, float t_0) {
    float t = clamp(t_0 * t_0 * (3.0 - 2.0 * t_0), 0.0, 1.0);
    int from_idx = 4 * from_idx_i;
    int to_idx = 4 * to_idx_i;
    float r = colors[from_idx + 0] + t * (colors[to_idx + 0] - colors[from_idx + 0]);
    float g = colors[from_idx + 1] + t * (colors[to_idx + 1] - colors[from_idx + 1]);
    float b = colors[from_idx + 2] + t * (colors[to_idx + 2] - colors[from_idx + 2]);
    return vec3(r, g, b);
}

vec3 compute_color() {
    if (color_count == 1) {
        int first_color = 4 * color_offset;
        return vec3(colors[first_color], colors[first_color + 1], colors[first_color + 2]);
    }
    float fade_count = float(color_count - 1);
    int color_index = int(fade_count * fragTexCoord.x);
    float true_t = fade_count * fragTexCoord.x - float(color_index);
    color_index = color_index + color_offset;
    return fade_rgb(color_index, color_index + 1, true_t);
}

//https://en.wikipedia.org/wiki/Catmull%E2%80%93Rom_spline
float catmull_rom(vec4 fft_data, float t) {
    float t3 = t * t * t;
    float t2 = t * t;

    float pk = fft_data.y;
    float mk = (fft_data.z - fft_data.x) / 2.0;
    float pk1 = fft_data.z;
    float mk1 = (fft_data.w - fft_data.y) / 2.0;

    float cof1 = 2.0 * t3 - 3.0 * t2 + 1.0;
    float cof2 = t3 - 2.0 * t2 + t;
    float cof3 = -2.0 * t3 + 3.0 * t2;
    float cof4 = t3 - t2;

    return pk * cof1 + mk * cof2 + pk1 * cof3 + mk1 * cof4;
}

float catmull_rom_derivative(vec4 fft_data, float t) {
    float t2 = t * t;

    float pk = fft_data.y;
    float mk = (fft_data.z - fft_data.x) / 2.0;
    float pk1 = fft_data.z;
    float mk1 = (fft_data.w - fft_data.y) / 2.0;

    float cof1 = 6.0 * t2 - 6 * t;
    float cof2 = 3.0 * t2 - 4.0 * t + 1;
    float cof3 = -6.0 * t2 + 6.0 * t;
    float cof4 = 3.0 * t2 - 2.0 * t;

    return pk * cof1 + mk * cof2 + pk1 * cof3 + mk1 * cof4;
}

float opaciti() {
    float sc = float(sample_count);
    int subline_idx = int(sc * fragTexCoord.x);
    float t = sc * fragTexCoord.x - subline_idx;

    if (subline_idx == 0 || subline_idx > sc - 2) {
        return 0.0;
    }
    vec4 fft_data = gain * vec4(
                fft_buffer[subline_idx - 1],
                fft_buffer[subline_idx],
                fft_buffer[subline_idx + 1],
                fft_buffer[subline_idx + 2]);

    float spline_h = catmull_rom(fft_data, t);
    float aspect_ratio = Tex_dim.y * sc / Tex_dim.x;
    float spline_slope = aspect_ratio * catmull_rom_derivative(fft_data, t);

    float frag_y = 1.0 - fragTexCoord.y;
    float dist = abs(frag_y - spline_h) * Tex_dim.y;
    float dist_norm = dist / sqrt(1 + spline_slope * spline_slope);

    if (dist_norm <= line_width) {
        return 1.0;
    }

    //  Gaussian blur
    float sigma = 14.0;
    if (should_glow != 1) {
        sigma = 0.0;
    }
    float glow_factor = 0.2 * exp(-(dist * dist) / (2 * sigma * sigma));
    finalColor = vec4(0.0, 0.0, 0.0, 0.0);
    return clamp(glow_factor, 0.0, 1.0);
}
