#version 430

in vec2 fragTexCoord;

layout(binding = 4) buffer FFT_history {
    float fft_history[];
};

uniform vec2 Tex_dim;
uniform int should_glow;
uniform int sample_count;
uniform int timeline_length;
uniform float line_width;
uniform float gain;
uniform int fft_offset;
uniform sampler2D tex;

out vec4 finalColor;

float temperature() {
    int freq_len = int(sample_count) / 2;
    int freq_idx = int(freq_len * (1 - fragTexCoord.y));
    float frag_pos = freq_len * (1 - fragTexCoord.y) - freq_idx;
    int time_idx = int(timeline_length * fragTexCoord.x) + fft_offset;
    if (time_idx >= timeline_length) {
        time_idx -= timeline_length;
    }

    float fft_val = gain * fft_history[freq_len * time_idx + freq_idx];
    float next_fft_val = gain * fft_history[freq_len * time_idx + freq_idx + 1];
    fft_val = fft_val + (next_fft_val - fft_val) * frag_pos;

    if (fft_val < 0.2) {
        fft_val = 0;
    }
    return clamp(fft_val, 0.0, 1.0);
}

void main() {
    float temperature = temperature();
    vec4 color = texture(tex, vec2(temperature, 0.0));
    finalColor = vec4(color.xyz, 1.2 * temperature);
}
