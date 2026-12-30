use std::io::Cursor;
use std::sync::atomic::{AtomicBool, Ordering};

use rodio::source::Source;
use rodio::{ChannelCount, Decoder, OutputStream, OutputStreamBuilder, SampleRate, Sink};

pub static ENABLED: AtomicBool = AtomicBool::new(true);

const EMBEDDED_MP3: &[u8] = include_bytes!("../resources/Bamboo_and_Jade.mp3");

pub struct Music {
    _output: OutputStream,
    _sink: Sink,
}

struct EnabledSource<S> {
    inner: S,
}

impl<S> Iterator for EnabledSource<S>
where
    S: Source,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if ENABLED.load(Ordering::Relaxed) {
            self.inner.next()
        } else {
            Some(0.0)
        }
    }
}

impl<S> Source for EnabledSource<S>
where
    S: Source,
{
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        self.inner.total_duration()
    }
}

pub fn start() -> Option<Music> {
    let mut output = OutputStreamBuilder::open_default_stream().ok()?;
    output.log_on_drop(false);
    let sink = Sink::connect_new(output.mixer());
    let source = Decoder::new(Cursor::new(EMBEDDED_MP3))
        .ok()?
        .amplify(0.8)
        .repeat_infinite();
    sink.append(EnabledSource { inner: source });

    Some(Music {
        _output: output,
        _sink: sink,
    })
}
