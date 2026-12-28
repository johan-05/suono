use crate::suono::AudioData;

use pipewire::Error;
use pipewire::keys::{MEDIA_CATEGORY, MEDIA_ROLE, MEDIA_TYPE, NODE_LATENCY, STREAM_CAPTURE_SINK};
use pipewire::properties::properties;
use pipewire::spa;
use pipewire::spa::utils::Direction;
use pipewire::stream::{Stream, StreamBox, StreamFlags};
use pipewire::{context::ContextBox, main_loop::MainLoopBox};

use spa::param::ParamType;
use spa::param::audio::{AudioFormat, AudioInfoRaw};
use spa::pod::{Object, Pod, Value, serialize::PodSerializer};
use spa::utils::SpaTypes;

use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;

pub fn pipewire_init(audio_data_arc: Arc<Mutex<AudioData>>) -> JoinHandle<Result<(), Error>> {
    thread::spawn(move || {
        let mainloop = MainLoopBox::new(None)?;
        let context = ContextBox::new(&mainloop.loop_(), None)?;
        let core = context.connect(None)?;
        let props = properties! {
            *MEDIA_TYPE => "Audio",
            *MEDIA_CATEGORY => "Capture",
            *MEDIA_ROLE => "Music",
            *STREAM_CAPTURE_SINK => "true",
            *NODE_LATENCY => "2048/48000",
        };

        let stream = StreamBox::new(&core, "suono", props)?;
        let pipewire_callback = pipewire_callback_thunk(audio_data_arc);
        let _listener = stream
            .add_local_listener()
            .process(pipewire_callback)
            .register()?;

        let stream_params_raw = stream_params_raw();
        let mut stream_paramters = [Pod::from_bytes(&stream_params_raw).unwrap()];

        stream.connect(
            Direction::Input,
            None,
            StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS,
            &mut stream_paramters,
        )?;
        mainloop.run();
        Ok(())
    })
}

fn pipewire_callback_thunk(
    audio_data_arc: Arc<Mutex<AudioData>>,
) -> impl Fn(&Stream, &mut AudioInfoRaw) {
    return move |stream: &Stream, _format: &mut AudioInfoRaw| {
        let Some(mut buffer) = stream.dequeue_buffer() else {
            return;
        };

        let datas = buffer.datas_mut();
        let data = &mut datas[0];
        let chunk = data.chunk();
        let size = chunk.size() as usize;
        let offset = chunk.offset() as usize;

        if let Some(slice) = data.data() {
            let valid_bytes = &slice[offset..offset + size];

            let samples: Vec<f32> = valid_bytes
                .chunks_exact(4)
                .map(|b| f32::from_ne_bytes(b.try_into().unwrap()))
                .collect();

            let mut m = audio_data_arc.lock().expect("unable to lock mutex");
            m.buffer.copy_from_slice(&samples); //[waveform_root..waveform_root + 2048]);
            m.timestamp = Instant::now();
            drop(m);
        }
    };
}

fn stream_params_raw() -> Vec<u8> {
    let mut audio_info = AudioInfoRaw::new();
    audio_info.set_format(AudioFormat::F32LE);
    let obj = Object {
        type_: SpaTypes::ObjectParamFormat.as_raw(),
        id: ParamType::EnumFormat.as_raw(),
        properties: audio_info.into(),
    };
    let values: Vec<u8> = PodSerializer::serialize(Cursor::new(Vec::new()), &Value::Object(obj))
        .unwrap()
        .0
        .into_inner();

    return values;
}
