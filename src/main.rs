mod circular;
mod colors;
mod config;
mod errors;
mod graphics;
mod pw_connections;
mod suono;

use crate::config::load_config_file;
use crate::suono::Suono;

/*

TODO:
    github + README.md          x
    example configs             x
    pw-robustifying             ✓
    tiling window               x
    graphic palcement           x

    shaders:
    color glow                  ✓
    util funcs                  x
    multiple graphics           ✓
    color system revamp         ✓
    make timeline less busy     ✓
    make waveform less busy     ✓
    vertical colors             ✓

    low_pri:
    shader fft                  x
    razor copy                  x
    temperature spectrogram     ✓
    post_processing             x
    fft aligned waveform        x
    cache scaled gradient tex   x

*/

fn main() {
    let config = load_config_file();
    let mut suono = Suono::init(config);

    while !suono.rl.window_should_close() {
        suono.update_screen_dimensions();
        suono.update_audio();
        suono.render();
    }
}
