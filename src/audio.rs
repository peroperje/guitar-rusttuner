use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

use pitch_detection::detector::PitchDetector;
use pitch_detection::detector::mcleod::McLeodDetector;

use crate::tuner::{TunerReading, TunerTracker};

pub fn start_audio_thread(tx: Sender<TunerReading>) {
    std::thread::spawn(move || {
        let sample_rate: usize = 44100;
        const WINDOW_SIZE: usize = 4096;
        const PADDING: usize = WINDOW_SIZE / 2;

        let mut tracker = TunerTracker::new();

        // Pokrećemo sistemski `parec` koji strimuje sirovi audio na stdout
        let mut child = Command::new("parec")
            .args([
                "--format=float32le", // 32-bitni float (little-endian), isti kao u cpal-u
                "--channels=1",       // Mono zvuk (dovoljan za gitaru)
                "--rate=44100",       // Sample rate
                "--latency-msec=20",  // Niska latencija da štimer ne kasni
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("Error: the command `parec` doesn't exist");

        let mut stdout = child.stdout.take().expect("Can't open stdout");

        let mut detector = McLeodDetector::new(WINDOW_SIZE, PADDING);
        let mut sample_buffer: Vec<f32> = Vec::with_capacity(WINDOW_SIZE);

        // Bafer za čitanje sirovih bajtova (1024 odbirka * 4 bajta po f32)
        let mut raw_bytes = [0u8; 4096];

        while let Ok(bytes_read) = stdout.read(&mut raw_bytes) {
            if bytes_read == 0 {
                break; // Strim je prekinut
            }

            // Svaka 4 bajta pretvaramo u jedan f32 odbirak
            for chunk in raw_bytes[..bytes_read].chunks_exact(4) {
                let sample = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                sample_buffer.push(sample);

                if sample_buffer.len() >= WINDOW_SIZE {
                    //1. Noise gate
                    let rms = (sample_buffer.iter().map(|s| s * s).sum::<f32>()
                        / WINDOW_SIZE as f32)
                        .sqrt();
                    //***New Code start
                    let detected_freq = if rms > 0.01 {
                        detector
                            .get_pitch(&sample_buffer, sample_rate, 5.0, 0.75)
                            .map(|p| p.frequency)
                    } else {
                        None
                    };

                    let reading = tracker.update(detected_freq);
                    let _ = tx.send(reading);

                    sample_buffer.drain(0..WINDOW_SIZE / 2);
                }
            }
        }

        // Gasimo `parec` proces ako nit izađe iz petlje
        let _ = child.kill();
    });
}
