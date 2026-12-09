use crate::config::{ColorDirection, GraphicConfig};
use raylib::prelude::*;
use std::slice;

pub fn setup_color_gradient_texture(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    config: &GraphicConfig,
) -> RenderTexture2D {
    let mut colors = config.color_scheme.colors.clone();
    let mut texture = match config.color_scheme.direction {
        ColorDirection::Vertical => {
            colors.reverse();
            rl.load_render_texture(thread, 1, colors.len() as u32)
                .expect("texture died")
        }
        ColorDirection::Horizontal => rl
            .load_render_texture(thread, colors.len() as u32, 1)
            .expect("texture died"),
    };
    let colors_raw: &[u8] = unsafe {
        slice::from_raw_parts(
            colors.as_ptr() as *const u8,
            colors.len() * size_of::<Color>(),
        )
    };
    texture
        .update_texture(&colors_raw)
        .expect("failed to update texture");
    texture.set_texture_wrap(&thread, TextureWrap::TEXTURE_WRAP_CLAMP);
    texture.set_texture_filter(&thread, TextureFilter::TEXTURE_FILTER_BILINEAR);

    return texture;
}

pub const BURGUNDY: [Color; 6] = [
    Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    },
    Color {
        r: 38,
        g: 5,
        b: 14,
        a: 255,
    },
    Color {
        r: 55,
        g: 8,
        b: 20,
        a: 255,
    },
    Color {
        r: 159,
        g: 20,
        b: 67,
        a: 255,
    },
    Color {
        r: 247,
        g: 55,
        b: 96,
        a: 255,
    },
    Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    },
];

//BB4691, CA7780, D8A973, e6df67, e6df67
pub const BUDA: [Color; 7] = [
    Color {
        r: 34,
        g: 32,
        b: 31,
        a: 255,
    },
    Color {
        r: 187,
        g: 70,
        b: 145,
        a: 255,
    },
    Color {
        r: 202,
        g: 119,
        b: 128,
        a: 255,
    },
    Color {
        r: 216,
        g: 169,
        b: 115,
        a: 255,
    },
    Color {
        r: 230,
        g: 223,
        b: 103,
        a: 255,
    },
    Color {
        r: 230,
        g: 223,
        b: 103,
        a: 255,
    },
    Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    },
];

pub const AURORA: [Color; 5] = [
    Color {
        r: 7,
        g: 17,
        b: 26,
        a: 255,
    },
    Color {
        r: 14,
        g: 46,
        b: 43,
        a: 255,
    },
    Color {
        r: 23,
        g: 169,
        b: 106,
        a: 255,
    },
    Color {
        r: 124,
        g: 255,
        b: 107,
        a: 255,
    },
    Color {
        r: 239,
        g: 255,
        b: 241,
        a: 255,
    },
];

pub const MAKO: [Color; 10] = [
    Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    },
    Color {
        r: 12,
        g: 3,
        b: 4,
        a: 255,
    },
    Color {
        r: 46,
        g: 29,
        b: 60,
        a: 255,
    },
    Color {
        r: 66,
        g: 60,
        b: 123,
        a: 255,
    },
    Color {
        r: 55,
        g: 101,
        b: 158,
        a: 255,
    },
    Color {
        r: 52,
        g: 143,
        b: 167,
        a: 255,
    },
    Color {
        r: 63,
        g: 183,
        b: 173,
        a: 255,
    },
    Color {
        r: 138,
        g: 217,
        b: 177,
        a: 255,
    },
    Color {
        r: 221,
        g: 245,
        b: 228,
        a: 255,
    },
    Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    },
];

pub const VIRIDIS: [Color; 8] = [
    Color {
        r: 68,
        g: 1,
        b: 84,
        a: 255,
    },
    Color {
        r: 65,
        g: 68,
        b: 135,
        a: 255,
    },
    Color {
        r: 42,
        g: 120,
        b: 142,
        a: 255,
    },
    Color {
        r: 34,
        g: 168,
        b: 132,
        a: 255,
    },
    Color {
        r: 122,
        g: 209,
        b: 81,
        a: 255,
    },
    Color {
        r: 213,
        g: 219,
        b: 24,
        a: 255,
    },
    Color {
        r: 253,
        g: 231,
        b: 37,
        a: 255,
    },
    Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    },
];

pub const INFERNO: [Color; 6] = [
    Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    },
    Color {
        r: 20,
        g: 11,
        b: 52,
        a: 255,
    },
    Color {
        r: 132,
        g: 32,
        b: 107,
        a: 255,
    },
    Color {
        r: 229,
        g: 92,
        b: 48,
        a: 255,
    },
    Color {
        r: 246,
        g: 215,
        b: 70,
        a: 255,
    },
    Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    },
];
