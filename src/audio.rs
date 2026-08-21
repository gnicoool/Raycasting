use rodio::{OutputStream, OutputStreamHandle, Sink, Decoder, Source};
use std::fs::File;
use std::io::BufReader;

pub struct AudioManager {
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    music_sink: Option<Sink>,
}

impl AudioManager {
    pub fn new() -> Self {
        let (stream, stream_handle) = OutputStream::try_default()
            .expect("No se pudo abrir el dispositivo de audio");

        AudioManager {
            _stream: stream,
            stream_handle,
            music_sink: None,
        }
    }

    pub fn play_background_music(&mut self, path: &str) {
        let sink = Sink::try_new(&self.stream_handle)
            .expect("No se pudo crear el sink de música");

        let file = BufReader::new(
            File::open(path).expect("No se encontró el archivo de música")
        );
        let source = Decoder::new(file)
            .expect("No se pudo decodificar el archivo de audio");

        sink.append(source.repeat_infinite());
        sink.set_volume(0.5);

        self.music_sink = Some(sink);
    }

    pub fn play_sound_effect(&self, path: &str) {
        let sink = Sink::try_new(&self.stream_handle)
            .expect("No se pudo crear el sink de efecto");

        let file = BufReader::new(
            File::open(path).expect("No se encontró el archivo de sonido")
        );
        let source = Decoder::new(file)
            .expect("No se pudo decodificar el efecto");

        sink.append(source);
        sink.detach();
    }

    pub fn stop_music(&mut self) {
        if let Some(sink) = &self.music_sink {
            sink.stop();
        }
    }
}