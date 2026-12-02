use crate::colors::setup_color_gradient_texture;
use crate::config::*;

use raylib::prelude::*;

pub struct Graphic {
    //config
    texture: RenderTexture2D,
    shader: Shader,
    position: GraphicPosition,
    //state
    pub width: f32,
    height: f32,
    topleft: (f32, f32),
}

impl Graphic {
    pub fn init(
        config: &GraphicConfig,
        sample_count: usize,
        timeline_length: usize,
        gain: f32,
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
    ) -> Graphic {
        let (width, height) = match config.position {
            GraphicPosition::Full => (1280.0, 720.0),
            GraphicPosition::Top | GraphicPosition::Bottom => (1280.0, 360.0),
            GraphicPosition::Left | GraphicPosition::Right => (640.0, 720.0),
            _ => (640.0, 360.0),
        };

        let topleft = match config.position {
            GraphicPosition::Full
            | GraphicPosition::TopLeft
            | GraphicPosition::Top
            | GraphicPosition::Left => (0.0, 0.0),
            GraphicPosition::Right | GraphicPosition::TopRight => (640.0, 0.0),
            GraphicPosition::BottomLeft | GraphicPosition::Bottom => (0.0, 360.0),
            GraphicPosition::BottomRight => (640.0, 360.0),
        };

        let mut shader = load_shader(config, rl, thread);

        buffer_uniforms(&mut shader, config, sample_count, timeline_length, gain);

        let texture = setup_color_gradient_texture(rl, thread, config);

        return Graphic {
            texture: texture,
            shader: shader,
            position: config.position,
            width: width,
            height: height,
            topleft: topleft,
        };
    }

    pub fn render(
        &mut self,
        d: &mut RaylibDrawHandle,
        timeline_offset: i32,
        fft_history_offset: i32,
    ) {
        let texture_dim = [self.width, self.height];
        let texture_dim_loc = self.shader.get_shader_location("Tex_dim");
        self.shader.set_shader_value(texture_dim_loc, texture_dim);

        let timeline_offset_loc = self.shader.get_shader_location("timeline_offset");
        self.shader
            .set_shader_value(timeline_offset_loc, timeline_offset);

        let fft_offset_loc = self.shader.get_shader_location("fft_offset");
        self.shader
            .set_shader_value(fft_offset_loc, fft_history_offset);

        let mut s = d.begin_shader_mode(&mut self.shader);
        s.draw_texture_pro(
            &self.texture,
            Rectangle {
                x: 0.0,
                y: 0.0,
                width: self.texture.width() as f32,
                height: self.texture.height() as f32,
            },
            Rectangle {
                x: self.topleft.0,
                y: self.topleft.1,
                width: self.width,
                height: self.height,
            },
            Vector2::ZERO,
            0.0,
            Color::BLUE,
        );
    }

    pub fn update(&mut self, new_width: f32, new_height: f32) {
        (self.width, self.height) = match self.position {
            GraphicPosition::Full => (new_width, new_height),
            GraphicPosition::Top | GraphicPosition::Bottom => (new_width, new_height / 2.0),
            GraphicPosition::Left | GraphicPosition::Right => (new_width / 2.0, new_height),
            _ => (new_width / 2.0, new_height / 2.0),
        };

        self.topleft = match self.position {
            GraphicPosition::Full
            | GraphicPosition::TopLeft
            | GraphicPosition::Top
            | GraphicPosition::Left => (0.0, 0.0),
            GraphicPosition::Right | GraphicPosition::TopRight => (self.width, 0.0),
            GraphicPosition::BottomLeft | GraphicPosition::Bottom => (0.0, self.height),
            GraphicPosition::BottomRight => (self.width, self.height),
        };
    }
}

fn load_shader(config: &GraphicConfig, rl: &mut RaylibHandle, thread: &RaylibThread) -> Shader {
    let fs_path = match (config.graphics_type, config.style) {
        (GraphicType::Spectrogram, GraphicStyle::Graph) => {
            Some("/home/johannes/rust/suono/shaders/spectrogram_graph.glsl")
        }
        (GraphicType::Spectrogram, GraphicStyle::Lines) => {
            Some("/home/johannes/rust/suono/shaders/spectrogram_lines.glsl")
        }
        (GraphicType::Spectrogram, GraphicStyle::Full) => {
            Some("/home/johannes/rust/suono/shaders/spectrogram_full.glsl")
        }
        (GraphicType::Spectrogram, GraphicStyle::Dots) => {
            Some("/home/johannes/rust/suono/shaders/spectrogram_dots.glsl")
        }
        (GraphicType::Waveform, GraphicStyle::Graph) => {
            Some("/home/johannes/rust/suono/shaders/waveform_graph.glsl")
        }
        (GraphicType::Waveform, GraphicStyle::Lines) => {
            Some("/home/johannes/rust/suono/shaders/waveform_lines.glsl")
        }
        (GraphicType::Waveform, GraphicStyle::Dots) => {
            Some("/home/johannes/rust/suono/shaders/waveform_dots.glsl")
        }
        (GraphicType::Waveform, GraphicStyle::DotsSingle) => {
            Some("/home/johannes/rust/suono/shaders/waveform_dots_single.glsl")
        }
        (GraphicType::Timeline, GraphicStyle::Lines) => {
            Some("/home/johannes/rust/suono/shaders/timeline_lines.glsl")
        }
        (GraphicType::Timeline, GraphicStyle::Graph) => {
            Some("/home/johannes/rust/suono/shaders/timeline_graph.glsl")
        }
        (GraphicType::Timeline, GraphicStyle::Full) => {
            Some("/home/johannes/rust/suono/shaders/timeline_full.glsl")
        }
        (GraphicType::Temperature, _) => Some("/home/johannes/rust/suono/shaders/temperature.glsl"),

        _ => Some("/home/johannes/rust/suono/shaders/spectrogram_full.glsl"),
    };
    return rl.load_shader(thread, None, fs_path);
}

fn buffer_uniforms(
    shader: &mut Shader,
    config: &GraphicConfig,
    sample_count: usize,
    timeline_length: usize,
    gain: f32,
) {
    let should_glow = config.color_scheme.glow as i32;
    let should_glow_loc = shader.get_shader_location("should_glow");
    shader.set_shader_value(should_glow_loc, should_glow);

    let line_width_loc = shader.get_shader_location("line_width");
    shader.set_shader_value(line_width_loc, config.line_width);

    let sample_count_loc = shader.get_shader_location("sample_count");
    shader.set_shader_value(sample_count_loc, sample_count as i32);

    let timeline_length_loc = shader.get_shader_location("timeline_length");
    shader.set_shader_value(timeline_length_loc, timeline_length as i32);

    let gain_loc = shader.get_shader_location("gain");
    shader.set_shader_value(gain_loc, gain);
}
