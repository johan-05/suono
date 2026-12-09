<p align="center">
  <img
    width="900"
    src="https://raw.githubusercontent.com/johan-05/suono/main/assets/suono_logo.png"
    alt="Suono - Audio visualized"
  />
</p>

# Suono &nbsp; - &nbsp; A modern GPU-rendered audio vizualizer
## Installation
Clone the repo:
```sh
git clone https://github.com/johan-05/suono
```
Then simply cd into it and build it:
```sh
cd suono
cargo build --release
```

## configuration
Configuration happens in `XDG_CONFIG_HOME/suono.conf`, usually located at `~/.config/suono.conf`

The [config templates](https://github.com/johan-05/suono/assets) are a great place to take inspiration.

The basic structure of the file is of one `[global]` section and up to four `[graphic]` sections

### Global
Settings that affect all graphics
```conf
[global]
background_color = 0c0c0f                     # Color annotated in Hex format without the "#"
background_image = /home/USER/path/to/img.png  # Use absolute paths, not relative ones
sample_count = 400                             # Dictates how many frequencies a Spectrogram samples
sample_interpolation_scalar = 0.75             # Adjusts the delay effect of Spectrograms
timeline_length = 400                          # Sets the amount of samples the Timeline shows
line_width = 1.8                               # Sets the thickness of lines
gain = 1.0                                     # Adjusts audio gain
```

### Graphics
Suono supports rendering up to four graphics simultaneously. Each one is market with a **`[Graphic]`** annotation <br />and crutially a **`type`** field which makes it into a **`Spectrogram`**, a **`Waveform`** a **`Timeline`** or a **`Temperature`** <br />
A graphic-element can be configured with the following attributes:

| Field     | Options                         |
| ----------| ------------------------------- |
| type      | `Spectrogram`, `Waveform`, `Timeline` or `Temperature` |
| position  | `full`, `left`, `right`, `top`, `bottom`, `topleft`,<br/> `topright`, `bottomleft` or `bottomright` |
<<<<<<< HEAD
| style  |`full`, `lines`, `graph`, `dots`, `dots_single`<br/> note that not all styles exist for all graphics |
| color_scheme | A list of colors in hex format `[RRGGBB, RRGGBB, RRGGBB]` <br/> Or use one of the built-in color-schemes <br/> `inferno`, `viridis`, `mako`, <br/> `aurora`, `burgundy`, `buda` |
=======
| style  |`full`, `lines`, `graph`, `dots`, `dots_single`<br/>
note that not all styles exist for all graphics |
| color_scheme | `[RRGGBB, RRGGBB, RRGGBB]` A list of colors in hex format or use one of the built in color-schemes `inferno`, `viridis`, `mako`, <br/> `aurora`, `burgundy`, `buda` |
>>>>>>> d9e3c85 (idk what im doing)
| color_direction | `vertical` or `horizontal` |
| color_glow | `true` or `false` |

Here is an example of what a graphics-element config could look like:
```conf
[graphic]
type = spectrogram
position = topleft
style = full
color_scheme = [02A797, 865991, CB2080]
color_direction = horizontal
color_glow = true
```

### Dependencies
Suono is currently only compatible with linux and pipewire. Make shure you have `pw-link` and `cargo` installed. Suono uses raylib for graphics which works best with OpenGL 3.3 but also works with older versions.
