use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use rodio::source::Source;
use rodio::{Decoder, OutputStream, OutputStreamBuilder, Sink};

pub static ENABLED: AtomicBool = AtomicBool::new(true);
static MUSIC: OnceLock<Mutex<Music>> = OnceLock::new();

const EMBEDDED_MP3: &[u8] = include_bytes!("../resources/Bamboo_and_Jade.mp3");

pub struct Music {
    _output: OutputStream,
    sink: Sink,
}

impl Music {
    pub fn set_enabled(&mut self, enabled: bool) {
        if enabled {
            self.sink.play();
        } else {
            self.sink.pause();
        }
    }
}

pub fn set_enabled(enabled: bool) {
    if let Some(music) = MUSIC.get().and_then(|music| music.lock().ok()) {
        let mut music = music;
        music.set_enabled(enabled);
    }
}

pub fn start() -> Option<()> {
    let mut output = OutputStreamBuilder::open_default_stream().ok()?;
    output.log_on_drop(false);
    let sink = Sink::connect_new(output.mixer());
    let source = Decoder::new(Cursor::new(EMBEDDED_MP3))
        .ok()?
        .amplify(0.8)
        .repeat_infinite();
    sink.append(source);

    if ENABLED.load(Ordering::Relaxed) {
        sink.play();
    } else {
        sink.pause();
    }

    let music = Music {
        _output: output,
        sink,
    };
    MUSIC.set(Mutex::new(music)).ok()?;
    Some(())
}
