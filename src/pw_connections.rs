use crate::suono::AudioData;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{DeviceId, StreamConfig};
use std::process::Command;
use std::sync::{Arc, Mutex};

pub type Channel = String;

pub fn pipewire_init(audio_data_arc: Arc<Mutex<AudioData>>) {
    let host = cpal::default_host();
    let device = host
        .device_by_id(&DeviceId::new(host.id(), "pipewire"))
        .expect("pipewire not found");

    create_audio_stream(device, audio_data_arc);

    let _com = std::process::Command::new("bash")
        .arg("-c")
        .arg("~/rust/suono/src/pw_redirect_sources.sh")
        .output()
        .unwrap();
}

fn create_audio_stream(device: cpal::Device, audio_data_arc: Arc<Mutex<AudioData>>) {
    let stream_config = StreamConfig {
        channels: 2,
        sample_rate: 44100,
        buffer_size: cpal::BufferSize::Fixed(1124),
    };

    let stream = device
        .build_input_stream(
            stream_config,
            move |source_data: &[f32], s| {
                let mut m = audio_data_arc.lock().expect("could not lock");
                let waveform_root = source_data
                    .iter()
                    .enumerate()
                    .take(200)
                    .min_by(|(_i1, s1), (_i2, s2)| s1.abs().total_cmp(&s2.abs()))
                    .map(|(i, _s)| i)
                    .unwrap_or(0usize);
                m.buffer
                    .copy_from_slice(&source_data[waveform_root..waveform_root + 2048]);
                m.timestamp = s.timestamp().callback.as_nanos() as u64
            },
            move |error| println!("Audio stream error {}", error),
            Some(std::time::Duration::from_secs(1)),
        )
        .expect("failed to make de strim");

    stream.play().expect("unable to play stream");
    Box::leak(Box::new(stream));
}

pub fn connect_to_channels() {
    let pw_link_output = pw_link_output();
    let (c_channels_l, c_channels_r) = get_connected_channels(&pw_link_output);
    let (s_channels_l, s_channels_r) = get_sink_channels(&pw_link_output);

    for channel in s_channels_l {
        if !c_channels_l.contains(&channel) {
            connect_channel_l(&channel);
        }
    }

    for channel in s_channels_r {
        if !c_channels_r.contains(&channel) {
            connect_channel_r(&channel);
        }
    }
}

fn pw_link_output() -> String {
    let pw_links = Command::new("pw-link")
        .arg("-l")
        .output()
        .expect("failed to pw-link -l");

    let link_string = String::from_utf8(pw_links.stdout).expect("corrupt string");

    return link_string;
}

fn get_connected_channels(pw_link_output: &String) -> (Vec<Channel>, Vec<Channel>) {
    let mut connected_links = pw_link_output
        .lines()
        .skip_while(|l| !(l.contains("suono") & !l.starts_with(" ")))
        .take_while(|l| l.starts_with("  ") | l.contains("suono"))
        .filter(|l| l.starts_with("  |<- "))
        .map(|l| l.strip_prefix("  |<- ").unwrap().to_string())
        .collect::<Vec<Channel>>();

    let half_len = connected_links.len() / 2;
    let right_connected_links = connected_links.drain(half_len..).collect::<Vec<Channel>>();
    let left_connected_links = connected_links;
    return (left_connected_links, right_connected_links);
}

fn get_sink_channels(pw_link_output: &String) -> (Vec<Channel>, Vec<Channel>) {
    let mut connected_links = pw_link_output
        .lines()
        .skip_while(|l| !(l.contains("sink:playback") & !l.starts_with(" ")))
        .take_while(|l| l.starts_with("  ") | l.contains("sink:playback"))
        .filter(|l| l.starts_with("  |<- "))
        .map(|l| l.strip_prefix("  |<- ").unwrap().to_string())
        .collect::<Vec<Channel>>();

    let half_len = connected_links.len() / 2;
    let right_connected_links = connected_links.drain(half_len..).collect::<Vec<Channel>>();
    let left_connected_links = connected_links;
    return (left_connected_links, right_connected_links);
}

fn connect_channel_l(channel: &Channel) {
    let _output = Command::new("pw-link")
        .arg(channel)
        .arg("alsa_capture.suono:input_FL")
        .output();
}

fn connect_channel_r(channel: &Channel) {
    let _output = Command::new("pw-link")
        .arg(channel)
        .arg("alsa_capture.suono:input_FR")
        .output();
}
